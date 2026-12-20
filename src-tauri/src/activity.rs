//! Optional local detail snapshots. No raw content, DNS names, arguments or executable paths.
use crate::Snapshot;
use rusqlite::{Connection,OptionalExtension,params};
use serde::{Serialize,Deserialize};
use std::collections::{BTreeMap,HashMap};

const LIMIT:usize=24;
pub const RETAIN:i64=86_400_000;
pub const MAX_BYTES:usize=24*1024;

#[derive(Debug,Serialize,Deserialize)]
pub struct Peer {
    pub pid:Option<u32>,
    pub process:Option<String>,
    pub remote:String,
    pub connections:usize,
}

#[derive(Debug,Serialize,Deserialize)]
pub struct Device {
    pub adapter:String,
    pub mac:String,
    pub ips:Vec<String>,
}

#[derive(Debug,Serialize,Deserialize)]
pub struct Context {
    pub at:i64,
    pub network_at:i64,
    #[serde(default)]
    pub inventory_at:Option<i64>,
    pub tcp_complete:bool,
    pub devices_complete:bool,
    pub peers:Vec<Peer>,
    pub devices:Vec<Device>,
}

#[derive(Debug,Serialize,Deserialize)]
pub struct Usage { pub enabled:bool,pub records:u64,pub bytes:u64,pub oldest:Option<i64> }

pub fn setup(db:&Connection)->rusqlite::Result<()>{
    db.execute_batch("CREATE TABLE IF NOT EXISTS detail_preferences (
            id INTEGER PRIMARY KEY CHECK(id=1), enabled INTEGER NOT NULL CHECK(enabled IN(0,1))
        );
        CREATE TABLE IF NOT EXISTS detail_samples (
            at INTEGER PRIMARY KEY, payload BLOB NOT NULL CHECK(length(payload)<=24576)
        );")
}

pub fn active(db:&Connection)->rusqlite::Result<bool>{
    db.query_row("SELECT COALESCE(MAX(enabled),0) FROM detail_preferences",[],|row|row.get(0))
}

pub fn expire(db:&Connection,now:i64,disabled:bool)->rusqlite::Result<()>{
    if disabled {
        db.execute("DELETE FROM detail_samples",[])?;
        db.execute("DELETE FROM detail_preferences",[])?;
    }else{
        db.execute("DELETE FROM detail_samples WHERE at < ? OR at > ?",params![now-RETAIN,now])?;
    }
    Ok(())
}

pub fn usage(db:&Connection,now:i64)->rusqlite::Result<Usage>{
    let enabled=active(db)?;
    db.query_row("SELECT COUNT(*), COALESCE(SUM(length(payload)),0), MIN(at) FROM detail_samples WHERE at>=? AND at<=?",
        params![now-RETAIN,now],|r|Ok(Usage{enabled,records:r.get(0)?,bytes:r.get(1)?,oldest:r.get(2)?}))
}

pub fn read(db:&Connection,at:i64,now:i64)->rusqlite::Result<Option<Context>>{
    if at<now-RETAIN || at>now || !active(db)?{return Ok(None);}
    let raw:Option<Vec<u8>>=db.query_row("SELECT payload FROM detail_samples WHERE at=? AND length(payload)<=24576",[at],|r|r.get(0)).optional()?;
    raw.map(|bytes|serde_json::from_slice::<Context>(&bytes).map_err(|e|
        rusqlite::Error::FromSqlConversionFailure(0,rusqlite::types::Type::Blob,Box::new(e)))).transpose()
}

fn limited(s:&str,n:usize)->String {s.chars().take(n).collect()}

pub fn capture(s:&Snapshot)->Context{
    let names:HashMap<u32,&str>=s.processes.iter().map(|p|(p.pid,p.name.as_str())).collect();
    let mut connections=BTreeMap::new();
    for row in &s.sockets {
        if row.protocol!="TCP"||row.state!="ESTABLISHED" {continue;}
        if let Some(remote)=row.remote.as_deref(){
            *connections.entry((row.pid,remote)).or_insert(0usize)+=1;
        }
    }
    let complete=connections.len()<=LIMIT && !s.errors.iter().any(|e|e.to_lowercase().starts_with("tcp"));
    let mut items:Vec<_>=connections.into_iter().collect();
    items.sort_by_key(|(_,n)|std::cmp::Reverse(*n));
    let peers=items.into_iter().take(LIMIT).map(|((pid,remote),connections)|Peer{
        pid,connections,remote:limited(remote,96),
        process:pid.and_then(|id|names.get(&id)).map(|n|limited(n,72))
    }).collect();
    let mut nodes=BTreeMap::new();
    let mut devices_complete=s.lan.neighbors_ok&&!s.lan.limited&&s.lan.errors.is_empty();
    if s.lan.neighbors_ok{
        for neighbor in &s.lan.neighbors {
            let ips=nodes.entry((&neighbor.adapter,&neighbor.mac)).or_insert_with(Vec::new);
            if ips.len()<4 {ips.push(neighbor.ip.to_string());}
            else {devices_complete=false;}
        }
    }
    devices_complete &= nodes.len()<=LIMIT;
    let devices=nodes.into_iter().take(LIMIT).map(|((name,mac),ips)|Device{
        adapter:limited(name,72),mac:limited(mac,17),ips
    }).collect();
    Context {at:s.point.at,network_at:s.lan.at,inventory_at:Some(s.inventory_at),tcp_complete:complete,devices_complete,peers,devices}
}

pub fn write(db:&Connection,mut value:Context)->rusqlite::Result<()>{
    let mut bytes=serde_json::to_vec(&value).map_err(|_|rusqlite::Error::InvalidQuery)?;
    while bytes.len()>MAX_BYTES{
        if value.devices.len()>value.peers.len(){
            value.devices.pop();value.devices_complete=false;
        }else if value.peers.pop().is_some(){value.tcp_complete=false;}
        else{return Err(rusqlite::Error::InvalidQuery);}
        bytes=serde_json::to_vec(&value).map_err(|_|rusqlite::Error::InvalidQuery)?;
    }
    db.execute("INSERT INTO detail_samples(at,payload) VALUES(?,?)",params![value.at,bytes])?;
    Ok(())
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn disabled_by_default_and_expired_reads_blocked(){
        let db=Connection::open_in_memory().unwrap();
        setup(&db).unwrap();
        assert!(!active(&db).unwrap());
        let at=100_000_000;
        db.execute("INSERT INTO detail_preferences VALUES(1,1)",[]).unwrap();
        let data=Context{at,network_at:at,inventory_at:None,tcp_complete:true,devices_complete:true,
            devices:vec![],peers:vec![Peer{process:Some("test".into()),remote:"192.0.2.1:443".into(),pid:Some(12),connections:2}]};
        write(&db,data).unwrap();
        assert_eq!(read(&db,at,at+1).unwrap().unwrap().peers[0].connections,2);
        assert!(read(&db,at,at+RETAIN+1).unwrap().is_none());
        expire(&db,at+RETAIN+1,false).unwrap();
        assert_eq!(usage(&db,at).unwrap().records,0);
        expire(&db,at,true).unwrap();
        assert!(!active(&db).unwrap());
    }
    #[test]
    fn capture_is_local_bounded_and_excludes_listeners(){
        let mut sample=crate::Collector::new().unwrap().sample(false);
        sample.sockets.clear();
        let mut row=crate::sockets::Socket{protocol:"TCP",local:"127.0.0.1:123".into(),
            remote:Some("192.0.2.1:443".into()),state:"LISTEN",pid:Some(123),inode:None,observed_ms:None};
        sample.sockets.push(row.clone());
        assert!(capture(&sample).peers.is_empty());
        row.state="ESTABLISHED";
        for id in 1..36 {
            row.pid=Some(id);
            sample.sockets.push(row.clone());
        }
        sample.sockets.push(row.clone());
        let details=capture(&sample);
        assert!(!details.tcp_complete);
        assert_eq!(details.peers.len(),LIMIT);
        assert_eq!(details.peers[0].connections,2);
        assert_eq!(details.peers[0].pid,Some(35));
    }
}
