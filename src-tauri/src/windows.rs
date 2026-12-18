use super::{Socket, Tables};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddrV6};
use windows_sys::Win32::NetworkManagement::IpHelper::*;
use windows_sys::Win32::Networking::WinSock::{AF_INET,AF_INET6};

fn state(code: u32) -> &'static str {
    ["UNKNOWN","CLOSED","LISTEN","SYN_SENT","SYN_RECEIVED","ESTABLISHED",
     "FIN_WAIT_1","FIN_WAIT_2","CLOSE_WAIT","CLOSING","LAST_ACK","TIME_WAIT","DELETE_TCB"]
        .get(code as usize).copied().unwrap_or("UNKNOWN")
}
fn port(n: u32) -> u16 { u16::from_be(n as u16) }
fn v4(ip: u32,p: u32)->String {
    format!("{}:{}",Ipv4Addr::from(ip.to_ne_bytes()),port(p))
}
fn v6(ip:[u8;16],scope:u32,p:u32)->String {
    SocketAddrV6::new(Ipv6Addr::from(ip),port(p),0,scope).to_string()
}

// Each owner-PID table starts with a DWORD count and DWORD-aligned plain data.
// The table may grow between the two calls. Bound retries, allocation and row count.
fn rows<T: Copy>(family:u16,tcp:bool,convert:impl Fn(T)->Socket) -> Result<Vec<Socket>,String> {
    let mut buffer=Vec::<u32>::new();
    for _ in 0..4 {
        let mut size=(buffer.len()*4) as u32;
        let ptr=if size==0 {std::ptr::null_mut()} else {buffer.as_mut_ptr().cast()};
        let result=unsafe {
            if tcp {GetExtendedTcpTable(ptr,&mut size,0,family as u32,TCP_TABLE_OWNER_PID_ALL,0)}
            else {GetExtendedUdpTable(ptr,&mut size,0,family as u32,UDP_TABLE_OWNER_PID,0)}
        };
        if result==122 && size<=32*1024*1024 {
            buffer.resize((size as usize).div_ceil(4),0);
            continue;
        }
        if result!=0 { return Err(format!("IP Helper {result}")); }
        let count=*buffer.first().ok_or("Missing row count")? as usize;
        let bytes=std::mem::size_of::<T>();
        if count>(buffer.len()-1)*4/bytes {return Err("Invalid row count".into());}
        // All four private call sites below use the matching repr(C) Windows integer row.
        let ptr=buffer[1..].as_ptr().cast::<T>();
        return Ok((0..count).map(|i|convert(unsafe{ptr.add(i).read_unaligned()})).collect());
    }
    Err("Socket table changed too quickly".into())
}
pub fn read()->Tables {
    let mut result=Tables::default();
    let mut add=|table:&str, data:Result<Vec<Socket>,String>|match data {
        Ok(mut sockets)=>result.sockets.append(&mut sockets),
        Err(e)=>result.errors.push(format!("{table}: {e}")),
    };
    add("TCP4",rows(AF_INET,true,|r:MIB_TCPROW_OWNER_PID|Socket{
        protocol:"TCP",local:v4(r.dwLocalAddr,r.dwLocalPort),
        remote:(r.dwState!=2).then(||v4(r.dwRemoteAddr,r.dwRemotePort)),
        state:state(r.dwState),pid:(r.dwOwningPid!=0).then_some(r.dwOwningPid),inode:None,observed_ms:None
    }));
    add("TCP6",rows(AF_INET6,true,|r:MIB_TCP6ROW_OWNER_PID|Socket{
        protocol:"TCP",local:v6(r.ucLocalAddr,r.dwLocalScopeId,r.dwLocalPort),
        remote:(r.dwState!=2).then(||v6(r.ucRemoteAddr,r.dwRemoteScopeId,r.dwRemotePort)),
        state:state(r.dwState),pid:(r.dwOwningPid!=0).then_some(r.dwOwningPid),inode:None,observed_ms:None
    }));
    add("UDP4",rows(AF_INET,false,|r:MIB_UDPROW_OWNER_PID|Socket{
        protocol:"UDP",local:v4(r.dwLocalAddr,r.dwLocalPort),remote:None,
        state:"BOUND",pid:(r.dwOwningPid!=0).then_some(r.dwOwningPid),inode:None,observed_ms:None
    }));
    add("UDP6",rows(AF_INET6,false,|r:MIB_UDP6ROW_OWNER_PID|Socket{
        protocol:"UDP",local:v6(r.ucLocalAddr,r.dwLocalScopeId,r.dwLocalPort),remote:None,
        state:"BOUND",pid:(r.dwOwningPid!=0).then_some(r.dwOwningPid),inode:None,observed_ms:None
    }));
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn network_order() {
        assert_eq!(v4(u32::from_ne_bytes([127,0,0,1]),(443u16).to_be() as u32),"127.0.0.1:443");
        assert_eq!(state(5),"ESTABLISHED");
        assert_eq!(state(42),"UNKNOWN");
    }
    #[test] fn reads_system_tables() {
        let tables=read();
        assert!(tables.errors.is_empty(),"{:?}",tables.errors);
        println!("{} socket rows, {} with PID",tables.sockets.len(),tables.sockets.iter().filter(|s|s.pid.is_some()).count());
    }
}
