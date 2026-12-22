use super::{Socket,Tables};
use std::{collections::HashMap,fs,net::{Ipv4Addr,Ipv6Addr}};

fn address(value:&str)->Option<(String,u16)> {
    let (hex,p)=value.split_once(':')?;
    if !hex.is_ascii() {return None;}
    let port=u16::from_str_radix(p,16).ok()?;
    let word=|s:&str|u32::from_str_radix(s,16).ok().map(u32::to_ne_bytes);
    let ip=match hex.len() {
        8=>Ipv4Addr::from(word(hex)?).to_string(),
        32=>{
            let mut addr=[0;16];
            for i in 0..4 {addr[i*4..i*4+4].copy_from_slice(&word(&hex[i*8..i*8+8])?);}
            format!("[{}]",Ipv6Addr::from(addr))
        }
        _=>return None,
    };
    Some((format!("{ip}:{port}"),port))
}
fn parse(line:&str,tcp:bool)->Option<(u64, Socket)> {
    let mut fields=line.split_whitespace();
    let local=address(fields.nth(1)?)?.0;
    let (remote,port)=address(fields.next()?)?;
    let code=fields.next()?;
    let inode=fields.nth(5)?.parse().ok()?;
    let state=if tcp {
        match code {
            "01"=>"ESTABLISHED","02"=>"SYN_SENT","03"|"0C"=>"SYN_RECEIVED",
            "04"=>"FIN_WAIT_1","05"=>"FIN_WAIT_2","06"=>"TIME_WAIT","07"=>"CLOSED",
            "08"=>"CLOSE_WAIT","09"=>"LAST_ACK","0A"=>"LISTEN","0B"=>"CLOSING",_=>"UNKNOWN"
        }
    } else if port==0 {"BOUND"} else {"CONNECTED"};
    Some((inode,Socket{protocol:if tcp {"TCP"}else{"UDP"},local,
        remote:(port!=0).then_some(remote),state,pid:None,
        inode:(inode!=0).then_some(inode),observed_ms:None}))
}
fn owners()->HashMap<u64,(u32,bool)> {
    let mut map=HashMap::new();
    let Ok(procs)=fs::read_dir("/proc") else{return map};
    for proc in procs.flatten() {
        let Ok(pid)=proc.file_name().to_string_lossy().parse::<u32>() else{continue};
        let Ok(fds)=fs::read_dir(proc.path().join("fd")) else{continue};
        for fd in fds.flatten() {
            if let Ok(link)=fs::read_link(fd.path()) {
                if let Some(id)=link.to_str().and_then(|s|s.strip_prefix("socket:["))
                    .and_then(|s|s.strip_suffix(']')).and_then(|s|s.parse::<u64>().ok()) {
                    map.entry(id).and_modify(|(first,shared):&mut (u32,bool)|{
                        *shared|=*first!=pid;
                        *first=(*first).min(pid);
                    }).or_insert((pid,false));
                }
            }
        }
    }
    map
}
pub fn read()->Tables {
    let mut tables=Tables::default();
    let pids=owners();
    for name in ["tcp","tcp6","udp","udp6"] {
        match fs::read_to_string(format!("/proc/net/{name}")) {
            Ok(raw)=>{
                let mut invalid=0;
                for line in raw.lines().skip(1) {
                    if let Some((inode,mut s))=parse(line,name.starts_with("tcp")) {
                        if let Some(&(pid,shared))=pids.get(&inode) {
                            s.pid=Some(pid);
                            if shared {tables.shared_inodes.insert(inode);}
                        }
                        tables.sockets.push(s);
                    } else {invalid+=1;}
                }
                if invalid>0 {tables.errors.push(format!("{name}: {invalid} invalid rows"));}
            },
            Err(e)=>tables.errors.push(format!("{name}: {e}"))
        }
    }
    tables
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn handles_proc_and_ipv6() {
        let (inode,socket)=parse("0: 0100007F:01BB 00000000:0000 0A 0:0 00:0 0 1000 0 8822",true).unwrap();
        assert_eq!(socket.local,"127.0.0.1:443");
        assert!(socket.remote.is_none());
        assert_eq!(inode,8822);
        assert_eq!(socket.state,"LISTEN");
        assert_eq!(address("00000000000000000000000001000000:1F90").unwrap().0,"[::1]:8080");
        assert!(parse("invalid",true).is_none());
        assert!(address("XYZ:FF").is_none());
    }
}
