use super::{Bytes, Counter, Flow, SocketKey};
use std::{
    io,
    mem::size_of,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    os::fd::{AsRawFd, FromRawFd, OwnedFd},
    time::{Duration, Instant},
};

// Linux UAPI: sock_diag.h, inet_diag.h, netlink.h and tcp.h.
const HEADER: usize = 16;
const DIAG: u16 = 20;
const DIAG_MSG: usize = 72;
const INFO: u16 = 2;
const ESTABLISHED: u8 = 1;
const DONE: u16 = 3;
const ERROR: u16 = 2;
const DUMP_INTERRUPTED: u16 = 0x10;
const MAX_ROWS: usize = 8192;
const TIME_LIMIT: Duration = Duration::from_millis(180);
const SEQUENCE: u32 = 1;

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Incomplete Linux TCP socket counter dump",
    )
}

fn u16_at(b: &[u8], at: usize) -> u16 {
    u16::from_ne_bytes(b[at..at + 2].try_into().unwrap())
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_ne_bytes(b[at..at + 4].try_into().unwrap())
}

fn counters(info: &[u8]) -> Option<Bytes> {
    // tcp_info layout offsets through Linux's two cumulative application byte counters.
    let tx = u64::from_ne_bytes(info.get(120..128)?.try_into().ok()?);
    let rx = u64::from_ne_bytes(info.get(128..136)?.try_into().ok()?);
    Some(Bytes { rx, tx })
}

fn fields(bytes: &[u8]) -> io::Result<(u16, &[u8], &[u8])> {
    if bytes.len() < 4 {
        return Err(invalid());
    }
    let len = usize::from(u16_at(bytes, 0));
    if len < 4 || len > bytes.len() {
        return Err(invalid());
    }
    Ok((
        u16_at(bytes, 2) & 0x3fff,
        &bytes[4..len],
        &bytes[len.next_multiple_of(4).min(bytes.len())..],
    ))
}

fn record(data: &[u8], family: u8) -> io::Result<Option<Counter>> {
    if data.len() < DIAG_MSG || data[0] != family || data[1] != ESTABLISHED {
        return Err(invalid());
    }
    let mut attrs = &data[DIAG_MSG..];
    let mut measured = None;
    while !attrs.is_empty() {
        let (kind, body, rest) = fields(attrs)?;
        if kind == INFO {
            measured = counters(body);
        }
        attrs = rest;
    }
    let Some(bytes) = measured else {
        return Ok(None);
    };
    let cookie = [u32_at(data, 44), u32_at(data, 48)];
    if cookie == [u32::MAX; 2] {
        return Ok(None);
    }
    let endpoint = |address, port| {
        let ip = if family == libc::AF_INET as u8 {
            IpAddr::V4(Ipv4Addr::from(
                <[u8; 4]>::try_from(&data[address..address + 4]).unwrap(),
            ))
        } else {
            IpAddr::V6(Ipv6Addr::from(
                <[u8; 16]>::try_from(&data[address..address + 16]).unwrap(),
            ))
        };
        SocketAddr::new(
            ip,
            u16::from_be_bytes(data[port..port + 2].try_into().unwrap()),
        )
    };
    Ok(Some(Counter {
        key: SocketKey {
            flow: Flow {
                inode: u64::from(u32_at(data, 68)),
                local: endpoint(8, 4),
                remote: endpoint(24, 6),
            },
            cookie,
        },
        bytes,
    }))
}

fn parse_datagram(
    mut data: &[u8],
    family: u8,
    examined: &mut usize,
    rows: &mut Vec<Counter>,
) -> io::Result<bool> {
    while !data.is_empty() {
        if data.len() < HEADER {
            return Err(invalid());
        }
        let len = u32_at(data, 0) as usize;
        if len < HEADER
            || len > data.len()
            || u32_at(data, 8) != SEQUENCE
            || u16_at(data, 6) & DUMP_INTERRUPTED != 0
        {
            return Err(invalid());
        }
        let body = &data[HEADER..len];
        match u16_at(data, 4) {
            DONE if body.is_empty() || (body.len() >= 4 && u32_at(body, 0) == 0) => {
                return Ok(true)
            }
            DIAG => {
                *examined += 1;
                if *examined > MAX_ROWS {
                    return Err(io::Error::other(
                        "Linux TCP counter dump exceeds its row limit",
                    ));
                }
                if let Some(record) = record(body, family)? {
                    rows.push(record);
                }
            }
            ERROR if body.len() >= 4 => {
                let code = u32_at(body, 0) as i32;
                return Err(code
                    .checked_neg()
                    .filter(|n| *n > 0)
                    .map_or_else(invalid, io::Error::from_raw_os_error));
            }
            _ => return Err(invalid()),
        }
        data = &data[len.next_multiple_of(4).min(data.len())..];
    }
    Ok(false)
}

fn request(family: u8) -> [u8; 72] {
    let mut query = [0; 72]; // nlmsghdr + inet_diag_req_v2
    query[..4].copy_from_slice(&72u32.to_ne_bytes());
    query[4..6].copy_from_slice(&DIAG.to_ne_bytes());
    query[6..8]
        .copy_from_slice(&(libc::NLM_F_REQUEST as u16 | libc::NLM_F_DUMP as u16).to_ne_bytes());
    query[8..12].copy_from_slice(&SEQUENCE.to_ne_bytes());
    query[16] = family;
    query[17] = libc::IPPROTO_TCP as u8;
    query[18] = 1 << (INFO - 1);
    query[20..24].copy_from_slice(&(1u32 << ESTABLISHED).to_ne_bytes());
    query[64..72].fill(0xff); // INET_DIAG_NOCOOKIE
    query
}

fn read_family(
    family: libc::c_int,
    examined: &mut usize,
    rows: &mut Vec<Counter>,
) -> io::Result<()> {
    // SAFETY: socket creates a new owned descriptor. Addresses below are fully initialized C structs.
    let raw = unsafe {
        libc::socket(
            libc::AF_NETLINK,
            libc::SOCK_RAW | libc::SOCK_CLOEXEC,
            libc::NETLINK_SOCK_DIAG,
        )
    };
    if raw < 0 {
        return Err(io::Error::last_os_error());
    }
    let fd = unsafe { OwnedFd::from_raw_fd(raw) };
    let raw = fd.as_raw_fd();
    let mut address: libc::sockaddr_nl = unsafe { std::mem::zeroed() };
    address.nl_family = libc::AF_NETLINK as libc::sa_family_t;
    let addr_len = size_of::<libc::sockaddr_nl>() as libc::socklen_t;
    let address_ptr = (&address as *const libc::sockaddr_nl).cast::<libc::sockaddr>();
    let timeout = libc::timeval {
        tv_sec: 0,
        tv_usec: 80_000,
    };
    let query = request(family as u8);
    // SAFETY: pointers refer to the live address, timeval and request buffers with the given lengths.
    unsafe {
        if libc::bind(raw, address_ptr, addr_len) != 0
            || libc::setsockopt(
                raw,
                libc::SOL_SOCKET,
                libc::SO_RCVTIMEO,
                (&timeout as *const libc::timeval).cast(),
                size_of::<libc::timeval>() as libc::socklen_t,
            ) != 0
            || libc::sendto(
                raw,
                query.as_ptr().cast(),
                query.len(),
                0,
                address_ptr,
                addr_len,
            ) < 0
        {
            return Err(io::Error::last_os_error());
        }
    }

    let mut buf = vec![0u8; 64 * 1024];
    let started = Instant::now();
    loop {
        if started.elapsed() > TIME_LIMIT {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "Linux TCP counter dump timed out",
            ));
        }
        let mut peer = address;
        let mut peer_len = addr_len;
        // SAFETY: recvfrom writes at most buf.len() bytes and fills the supplied peer address.
        let len = unsafe {
            libc::recvfrom(
                raw,
                buf.as_mut_ptr().cast(),
                buf.len(),
                libc::MSG_TRUNC,
                (&mut peer as *mut libc::sockaddr_nl).cast(),
                &mut peer_len,
            )
        };
        if len < 0 {
            return Err(io::Error::last_os_error());
        }
        if len == 0
            || len as usize > buf.len()
            || peer_len != addr_len
            || peer.nl_pid != 0
            || peer.nl_family != address.nl_family
        {
            return Err(invalid());
        }
        if parse_datagram(&buf[..len as usize], family as u8, examined, rows)? {
            return Ok(());
        }
    }
}

pub(super) fn sample() -> io::Result<(usize, Vec<Counter>, Option<String>)> {
    let mut examined = 0;
    let mut rows = Vec::new();
    let mut errors = Vec::new();
    for (family, label) in [(libc::AF_INET, "IPv4"), (libc::AF_INET6, "IPv6")] {
        let old_examined = examined;
        let old_len = rows.len();
        if let Err(error) = read_family(family, &mut examined, &mut rows) {
            examined = old_examined;
            rows.truncate(old_len);
            errors.push(format!("{label}: {error}"));
        }
    }
    if errors.len() == 2 {
        return Err(io::Error::other(errors.join(" · ")));
    }
    Ok((
        examined,
        rows,
        (!errors.is_empty()).then(|| errors.join(" · ")),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::{TcpListener, TcpStream},
        thread,
    };

    #[test]
    fn linux_tcp_info_counts_known_bidirectional_payload() {
        fn info(stream: &TcpStream) -> Bytes {
            let mut data = [0u8; 256];
            let mut len = data.len() as libc::socklen_t;
            // SAFETY: len is a writable length and data has that many bytes.
            assert_eq!(
                unsafe {
                    libc::getsockopt(
                        stream.as_raw_fd(),
                        libc::IPPROTO_TCP,
                        libc::TCP_INFO,
                        data.as_mut_ptr().cast(),
                        &mut len,
                    )
                },
                0
            );
            counters(&data[..len as usize]).unwrap()
        }
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (mut server, _) = listener.accept().unwrap();
        let initial = info(&client);
        let outgoing = vec![0x41; 32768];
        let incoming = vec![0x42; 16384];
        client.write_all(&outgoing).unwrap();
        server.read_exact(&mut vec![0; outgoing.len()]).unwrap();
        server.write_all(&incoming).unwrap();
        client.read_exact(&mut vec![0; incoming.len()]).unwrap();
        let expected = Bytes {
            rx: incoming.len() as u64,
            tx: outgoing.len() as u64,
        };
        let started = Instant::now();
        loop {
            let measured = info(&client).delta(initial).unwrap();
            if measured == expected {
                break;
            }
            assert!(
                started.elapsed() < Duration::from_secs(2),
                "{measured:?} vs {expected:?}"
            );
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn truncated_and_interrupted_dumps_are_rejected() {
        let mut examined = 0;
        let mut rows = Vec::new();
        let mut done = [0; HEADER];
        done[..4].copy_from_slice(&(HEADER as u32).to_ne_bytes());
        done[4..6].copy_from_slice(&DONE.to_ne_bytes());
        done[8..12].copy_from_slice(&SEQUENCE.to_ne_bytes());
        assert!(parse_datagram(&done, 2, &mut examined, &mut rows).unwrap());
        assert!(parse_datagram(&done[..15], 2, &mut examined, &mut rows).is_err());
        done[6..8].copy_from_slice(&DUMP_INTERRUPTED.to_ne_bytes());
        assert!(parse_datagram(&done, 2, &mut examined, &mut rows).is_err());
        assert!(counters(&[0; 135]).is_none());
    }

    #[test]
    fn diag_message_decodes_ipv4_and_ipv6_socket_keys_and_payload_counters() {
        for (family, ip) in [(libc::AF_INET, "127.0.0.1"), (libc::AF_INET6, "::1")] {
            let mut datagram = [0u8; HEADER + DIAG_MSG + 4 + 136];
            let len = datagram.len() as u32;
            datagram[..4].copy_from_slice(&len.to_ne_bytes());
            datagram[4..6].copy_from_slice(&DIAG.to_ne_bytes());
            datagram[8..12].copy_from_slice(&SEQUENCE.to_ne_bytes());
            let data = &mut datagram[HEADER..];
            data[0] = family as u8;
            data[1] = ESTABLISHED;
            data[4..6].copy_from_slice(&1234u16.to_be_bytes());
            data[6..8].copy_from_slice(&4321u16.to_be_bytes());
            if family == libc::AF_INET {
                data[8..12].copy_from_slice(&[127, 0, 0, 1]);
                data[24..28].copy_from_slice(&[127, 0, 0, 1]);
            } else {
                data[23] = 1;
                data[39] = 1;
            }
            data[44..48].copy_from_slice(&5u32.to_ne_bytes());
            data[68..72].copy_from_slice(&9u32.to_ne_bytes());
            data[72..74].copy_from_slice(&140u16.to_ne_bytes());
            data[74..76].copy_from_slice(&INFO.to_ne_bytes());
            data[196..204].copy_from_slice(&12345u64.to_ne_bytes());
            data[204..212].copy_from_slice(&56789u64.to_ne_bytes());
            let mut examined = 0;
            let mut rows = Vec::new();
            assert!(!parse_datagram(&datagram, family as u8, &mut examined, &mut rows).unwrap());
            assert_eq!(examined, 1);
            assert_eq!(rows[0].key.cookie, [5, 0]);
            assert_eq!(rows[0].key.flow.inode, 9);
            assert_eq!(
                rows[0].key.flow.local,
                SocketAddr::new(ip.parse().unwrap(), 1234)
            );
            assert_eq!(
                rows[0].key.flow.remote,
                SocketAddr::new(ip.parse().unwrap(), 4321)
            );
            assert_eq!(
                rows[0].bytes,
                Bytes {
                    rx: 56789,
                    tx: 12345
                }
            );
        }
    }
}
