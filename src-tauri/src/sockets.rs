use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Socket {
    pub protocol: &'static str,
    pub local: String,
    pub remote: Option<String>,
    pub state: &'static str,
    pub pid: Option<u32>,
}

#[derive(Default, Debug)]
pub struct Tables {
    pub sockets: Vec<Socket>,
    pub errors: Vec<String>,
}

#[cfg(windows)]
#[path = "windows.rs"]
mod platform;
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;
pub use platform::read;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn observes_local_listener_and_connected_pair() {
        use std::net::{TcpListener,TcpStream,UdpSocket};
        let Ok(listener) = TcpListener::bind("127.0.0.1:0") else {
            eprintln!("No loopback binding available");
            return;
        };
        let addr=listener.local_addr().unwrap();
        let client=TcpStream::connect(addr).unwrap();
        let (_peer,_)=listener.accept().unwrap();
        let udp=UdpSocket::bind("127.0.0.1:0").unwrap();
        let tables=read();
        for (addr, state, protocol) in [
            (addr,"LISTEN","TCP"),
            (client.local_addr().unwrap(),"ESTABLISHED","TCP"),
            (udp.local_addr().unwrap(),"BOUND","UDP")
        ] {
            assert!(tables.sockets.iter().any(|s| s.pid==Some(std::process::id()) &&
                s.protocol==protocol && s.state==state && s.local==addr.to_string()),
                "missing local {protocol} {state}, table errors: {:?}",tables.errors);
        }
    }
}
