//! Exercise the full Linux collector against known traffic on loopback.
#[cfg(target_os = "linux")]
fn main() {
    use aegis::Collector;
    use std::{
        io::{Read, Write},
        net::{TcpListener, TcpStream},
        thread::sleep,
        time::Duration,
    };

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (mut peer, _) = listener.accept().unwrap();
    let mut collector = Collector::new().unwrap();
    let baseline = serde_json::to_value(&collector.sample(true).app_traffic).unwrap();
    assert_eq!(
        baseline["status"], "baseline",
        "TCP counter source: {}",
        baseline["error"]
    );

    let written = vec![0x41; 32768];
    let reply = vec![0x42; 16384];
    client.write_all(&written).unwrap();
    peer.read_exact(&mut vec![0; written.len()]).unwrap();
    peer.write_all(&reply).unwrap();
    client.read_exact(&mut vec![0; reply.len()]).unwrap();

    let pid = std::process::id();
    let expected = (written.len() + reply.len()) as u64;
    let (mut rx, mut tx) = (0, 0);
    for _ in 0..10 {
        sleep(Duration::from_millis(120));
        let sample = serde_json::to_value(&collector.sample(false).app_traffic).unwrap();
        assert_eq!(
            sample["status"], "ready",
            "TCP counter source: {}",
            sample["error"]
        );
        if let Some(row) = sample["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["pid"] == pid)
        {
            assert_eq!(row["sockets"], 2);
            rx += row["bytes"]["rx"].as_u64().unwrap();
            tx += row["bytes"]["tx"].as_u64().unwrap();
        }
        if rx >= expected && tx >= expected {
            break;
        }
    }

    assert_eq!((rx, tx), (expected, expected));
    println!(
        "APPLICATION TCP: PID {pid}, loopback two endpoints, RX={rx} TX={tx}, exact payload match"
    );
}

#[cfg(not(target_os = "linux"))]
fn main() {
    panic!("the TCP counter probe requires Linux");
}
