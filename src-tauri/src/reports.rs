//! Calendar bins arrive as verified, contiguous UTC millisecond intervals.
//! Volumes use monotonic counters collected only during observed intervals.
use crate::Interface;
use rusqlite::{Connection,params};
use serde::{Deserialize,Serialize};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Volume {
    last: Option<(i64,BTreeMap<String,(u64,u64)>)>,
    pub rx: u64,
    pub tx: u64,
    pub duration: u64,
}

impl Volume {
    pub fn update(&mut self, now:i64, interfaces:&[Interface], reset:bool) {
        let map:BTreeMap<_,_> = interfaces.iter().map(|a|
            (a.name.clone(),(a.received,a.sent))).collect();
        if map.is_empty() || map.len()!=interfaces.len() {
            self.clear_saved();
            self.last=None;
            return;
        }
        let old=self.last.replace((now,map));
        let Some((at,previous))=old else {return};
        let dt=now-at;
        if reset || !(0..=30_000).contains(&dt) {
            self.clear_saved();
            return;
        }
        if dt<200 || interfaces.len()!=previous.len(){return;}
        let mut rx=0u64;
        let mut tx=0u64;
        for a in interfaces {
            let Some(&(r,t))=previous.get(&a.name) else {return};
            let Some(down)=a.received.checked_sub(r) else {return};
            let Some(up)=a.sent.checked_sub(t) else {return};
            if a.rates.is_none() {return;}
            let Some(sum)=rx.checked_add(down) else {return};
            rx=sum;
            let Some(sum)=tx.checked_add(up) else {return};
            tx=sum;
        }
        let Some(r)=self.rx.checked_add(rx) else {return};
        let Some(t)=self.tx.checked_add(tx) else {return};
        if r>i64::MAX as u64 || t>i64::MAX as u64 {return;}
        self.rx=r;
        self.tx=t;
        self.duration+=dt as u64;
    }

    pub fn clear_saved(&mut self){
        self.rx=0;
        self.tx=0;
        self.duration=0;
    }
}

#[derive(Clone,Debug,Deserialize,Serialize)]
pub struct Slot {
    pub start:i64,
    pub end:i64,
    pub offset:i32,
}

impl Slot {
    pub fn valid(slots:&[Self])->bool{
        if slots.is_empty() || slots.len()>31 {return false;}
        slots.iter().all(|x| (0..=4_102_444_800_000).contains(&x.start)
            && x.end<=4_102_531_200_000 && x.end>x.start && x.end-x.start<=90_000_000
            && (-840..=840).contains(&x.offset))
            && slots.windows(2).all(|pair|pair[0].end==pair[1].start)
            && slots.last().unwrap().end-slots[0].start<=31*86_400_000+3_600_000
    }

    pub fn valid_pair(current:&[Self],previous:&[Self])->bool{
        Self::valid(current) && Self::valid(previous) &&
            previous.last().zip(current.first()).is_some_and(|(last,first)|last.end==first.start)
    }

    pub fn label(&self)->String{
        let seconds=self.start/1000 + i64::from(self.offset)*60;
        let Ok(d)=time::OffsetDateTime::from_unix_timestamp(seconds) else {return String::new()};
        let offset=self.offset.abs();
        format!("{:04}-{:02}-{:02} {:02}:{:02} {}{:02}:{:02}",
            d.year(),u8::from(d.month()),d.day(),d.hour(),d.minute(),
            if self.offset<0 {'-'} else {'+'},offset/60,offset%60)
    }
}

#[derive(Debug,Serialize,Deserialize,Clone)]
pub struct Bucket {
    pub slot:Slot,
    pub count:i64,
    pub cpu:Option<f64>, pub cpu_peak:Option<f64>, pub cpu_count:i64,
    pub ram:Option<f64>, pub ram_peak:Option<f64>, pub ram_count:i64,
    pub gpu:Option<f64>, pub gpu_peak:Option<f64>, pub gpu_count:i64,
    pub tcp_peak:Option<i64>,
    pub down_peak:Option<f64>,pub up_peak:Option<f64>,
    pub rx:Option<u64>,pub tx:Option<u64>,pub observed_ms:u64,
}

#[derive(Debug,Serialize,Deserialize)]
pub struct Comparison {
    pub current:Vec<Bucket>,
    pub previous:Vec<Bucket>,
}

pub fn collect(db:&Connection,slots:&[Slot])->rusqlite::Result<Vec<Bucket>>{
    if !Slot::valid(slots){return Err(rusqlite::Error::InvalidQuery);}
    let mut q=db.prepare("SELECT COUNT(*),
        AVG(cpu),MAX(cpu),COUNT(cpu),AVG(ram),MAX(ram),COUNT(ram),AVG(gpu),MAX(gpu),COUNT(gpu),
        MAX(established),MAX(down),MAX(up),SUM(v.rx),SUM(v.tx),COALESCE(SUM(v.duration),0)
        FROM samples s LEFT JOIN volumes v ON s.at=v.at WHERE s.at>=? AND s.at<?")?;
    slots.iter().map(|slot|q.query_row(params![slot.start,slot.end], |r| Ok(Bucket{
        slot:slot.clone(),count:r.get(0)?,
        cpu:r.get(1)?,cpu_peak:r.get(2)?,cpu_count:r.get(3)?,
        ram:r.get(4)?,ram_peak:r.get(5)?,ram_count:r.get(6)?,
        gpu:r.get(7)?,gpu_peak:r.get(8)?,gpu_count:r.get(9)?,
        tcp_peak:r.get(10)?,down_peak:r.get(11)?,up_peak:r.get(12)?,
        rx:r.get(13)?,tx:r.get(14)?,observed_ms:r.get(15)?,
    }))).collect()
}

#[cfg(test)]
mod tests{
    use super::*;
    fn adapter(name:&str,n:u64)->Interface{
        Interface{name:name.into(),ips:vec![],received:n,sent:n*2,rates:Some((1.,1.))}
    }

    #[test]
    fn exact_deltas_and_no_guesses_through_gaps(){
        let mut v=Volume::default();
        for (t,n,reset) in [(0,100,false),(1000,130,false),(3000,350,true),
            (5000,360,false),(8000,10,false),(60_000,800,false)]{
            v.update(t,&[adapter("eth",n)],reset);
            if t==1000 {assert_eq!((v.rx,v.tx,v.duration),(30,60,1000));}
            if t==5000 {assert_eq!((v.rx,v.tx,v.duration),(10,20,2000));}
        }
        assert_eq!((v.rx,v.tx,v.duration),(0,0,0));
        v.clear_saved();
        v.update(61_000,&[adapter("usb",900)],false);
        v.update(62_000,&[adapter("usb",904),adapter("eth",11)],false);
        assert_eq!(v.duration,0);
        v.update(63_000,&[adapter("usb",908),adapter("eth",12)],false);
        assert_eq!((v.rx,v.tx,v.duration),(5,10,1000));
    }

    #[test]
    fn validates_bounds_and_local_label(){
        let s=Slot{start:0,end:3_600_000,offset:60};
        assert_eq!(s.label(),"1970-01-01 01:00 +01:00");
        assert!(Slot::valid(std::slice::from_ref(&s)));
        assert!(!Slot::valid(&[s.clone(),s.clone()]));
        assert!(!Slot::valid(&[Slot{end:i64::MAX,..s}]));
        assert!(!Slot::valid(&[]));
        let next=Slot{start:3_600_000,end:7_200_000,offset:60};
        assert!(Slot::valid_pair(std::slice::from_ref(&next),std::slice::from_ref(&s)));
        assert!(!Slot::valid_pair(std::slice::from_ref(&s),std::slice::from_ref(&next)));
        assert!(!Slot::valid_pair(std::slice::from_ref(&next),&[]));
        let gap=Slot{start:7_200_000,end:10_800_000,offset:60};
        assert!(!Slot::valid_pair(&[gap],&[s]));
    }
}
