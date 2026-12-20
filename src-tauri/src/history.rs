use rusqlite::{params,Connection};
use serde::{Serialize,Deserialize};

#[derive(Debug,Serialize,Deserialize,Clone)]
pub struct Point {
    pub at:i64,
    pub cpu:Option<f64>,
    pub ram:Option<f64>,
    pub gpu:Option<f64>,
    pub down:Option<f64>,
    pub up:Option<f64>,
    pub established:Option<usize>,
}
pub struct History {
    db:Connection,
    last:i64,
    devices:crate::device_history::Archive,
    pub volume:crate::reports::Volume,
}
impl History {
    pub fn open(db:Connection)->rusqlite::Result<Self>{
        db.execute_batch("PRAGMA secure_delete=ON;
            CREATE TABLE IF NOT EXISTS preferences (id INTEGER PRIMARY KEY CHECK(id=1), days INTEGER NOT NULL);
            CREATE TABLE IF NOT EXISTS volumes (
                at INTEGER PRIMARY KEY, rx INTEGER NOT NULL, tx INTEGER NOT NULL, duration INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS samples (
                at INTEGER PRIMARY KEY, cpu REAL, ram REAL, gpu REAL,
                down REAL, up REAL, established INTEGER
            );")?;
        crate::activity::setup(&db)?;
        crate::event_archive::setup(&db)?;
        let devices=crate::device_history::Archive::open(&db,crate::epoch())?;
        let last=db.query_row("SELECT COALESCE(MAX(at),0) FROM samples",[],|row|row.get(0))?;
        Ok(Self{db,last,devices,volume:Default::default()})
    }
    pub fn capture_devices(&mut self, lan:&crate::lan::Lan, now:i64)->rusqlite::Result<()>{
        self.devices.capture(&mut self.db,lan,now)
    }
    pub fn device_history_settings(&self,now:i64)->rusqlite::Result<crate::device_history::Settings>{
        self.devices.settings(&self.db,now)
    }
    pub fn configure_devices(&mut self,days:u8,clear:bool,now:i64)->rusqlite::Result<crate::device_history::Settings>{
        self.devices.configure(&mut self.db,days,clear,now)
    }
    pub fn list_devices(&self,query:&str,page:u32,now:i64)->rusqlite::Result<crate::device_history::Page>{
        self.devices.list(&self.db,query,page,now)
    }
    pub fn device_timeline(&self,adapter:&str,mac:&str,now:i64)->rusqlite::Result<Vec<crate::device_history::Bucket>>{
        self.devices.timeline(&self.db,adapter,mac,now)
    }
    pub fn device_history_csv(&self,now:i64)->rusqlite::Result<Vec<u8>>{
        self.devices.csv(&self.db,now)
    }
    pub fn retention(&self) -> rusqlite::Result<u8> {
        self.db.query_row("SELECT COALESCE(MAX(days),0) FROM preferences",[],|row|row.get(0))
    }
    pub fn configure(&mut self, days:u8, now:i64)->rusqlite::Result<()> {
        if !matches!(days,0|1|7|30){return Err(rusqlite::Error::InvalidQuery);}
        let tx=self.db.transaction()?;
        tx.execute("INSERT OR REPLACE INTO preferences(id,days) VALUES(1,?)",[days])?;
        Self::expire(&tx,now,days)?;
        tx.commit()?;
        self.volume=Default::default();
        self.last=self.db.query_row("SELECT COALESCE(MAX(at),0) FROM samples",[],|row|row.get(0))?;
        Ok(())
    }
    pub fn archive_enabled(&self) -> rusqlite::Result<bool> {
        crate::event_archive::enabled(&self.db)
    }
    pub fn archive(&self,from:i64,until:i64,now:i64)->rusqlite::Result<crate::event_archive::Archive>{
        crate::event_archive::list(&self.db,from,until,self.retention()?,now)
    }
    pub fn set_archive(&mut self,active:bool,now:i64)->rusqlite::Result<()>{
        let days=self.retention()?;
        crate::event_archive::configure(&mut self.db,active,days,now)
    }
    pub fn record_archive(&mut self,at:i64,counts:[u32;8],now:i64)->rusqlite::Result<()>{
        let days=self.retention()?;
        crate::event_archive::add(&mut self.db,at,counts,days,now)
    }
    pub fn usage(&self,now:i64)->rusqlite::Result<crate::activity::Usage>{
        crate::activity::usage(&self.db,now)
    }
    pub fn read_context(&self,at:i64,now:i64)->rusqlite::Result<Option<crate::activity::Context>>{
        crate::activity::read(&self.db,at,now)
    }
    pub fn set_details(&mut self,enabled:bool,now:i64)->rusqlite::Result<crate::activity::Usage>{
        if enabled && self.retention()?==0{return Err(rusqlite::Error::InvalidQuery);}
        let tx=self.db.transaction()?;
        crate::activity::expire(&tx,now,!enabled)?;
        tx.execute("INSERT OR REPLACE INTO detail_preferences VALUES(1,?)",[enabled])?;
        tx.commit()?;
        self.usage(now)
    }
    pub fn save(&mut self,p:&Point,days:u8)->rusqlite::Result<()>{
        self.persist(p,days,None)
    }
    pub fn save_frame(&mut self,s:&crate::Snapshot,days:u8)->rusqlite::Result<()>{
        self.persist(&s.point,days,Some(s))
    }
    fn persist(&mut self,p:&Point,days:u8,frame:Option<&crate::Snapshot>)->rusqlite::Result<()>{
        if days==0 || (p.at>=self.last && p.at-self.last<60_000) {return Ok(());}
        if p.at<self.last {self.volume=Default::default();}
        let tx=self.db.transaction()?;
        Self::expire(&tx,p.at,days)?;
        if let Some(sample)=frame {
            if crate::activity::active(&tx)? {
                crate::activity::write(&tx,crate::activity::capture(sample))?;
            }
        }
        if self.volume.duration>0 {
            tx.execute("INSERT OR REPLACE INTO volumes VALUES(?,?,?,?)",params![p.at,self.volume.rx,self.volume.tx,self.volume.duration])?;
        }
        tx.execute("INSERT INTO samples VALUES(?,?,?,?,?,?,?)",params![p.at,p.cpu,p.ram,p.gpu,p.down,p.up,p.established])?;
        tx.commit()?;
        self.volume.clear_saved();
        self.last=p.at;
        Ok(())
    }
    fn expire(db:&Connection,now:i64,days:u8)->rusqlite::Result<()>{
        crate::activity::expire(db,now,days==0)?;
        crate::event_archive::expire(db,now,days)?;
        if days==0 {
            db.execute("DELETE FROM samples",[])?;
            db.execute("DELETE FROM volumes",[])?;
        } else {
            let since=now-i64::from(days)*86_400_000;
            db.execute("DELETE FROM samples WHERE at < ? OR at > ?",params![since,now])?;
            db.execute("DELETE FROM volumes WHERE at < ? OR at > ?",params![since,now])?;
        }
        Ok(())
    }
    pub fn prune(&mut self,now:i64,days:u8)->rusqlite::Result<()>{
        let tx=self.db.transaction()?;
        Self::expire(&tx,now,days)?;
        tx.commit()?;
        self.volume=Default::default();
        self.last=self.db.query_row("SELECT COALESCE(MAX(at),0) FROM samples",[],|row|row.get(0))?;
        Ok(())
    }
    pub fn report(&self,slots:&[crate::reports::Slot])->rusqlite::Result<Vec<crate::reports::Bucket>>{
        crate::reports::collect(&self.db,slots)
    }
    pub fn compare_reports(&mut self,current:&[crate::reports::Slot],previous:&[crate::reports::Slot])->rusqlite::Result<crate::reports::Comparison>{
        use crate::reports::{collect,Comparison,Slot};
        if !Slot::valid_pair(current,previous){return Err(rusqlite::Error::InvalidQuery);}
        let tx=self.db.transaction()?;
        let current=collect(&tx,current)?;
        let previous=collect(&tx,previous)?;
        tx.commit()?;
        Ok(Comparison{current,previous})
    }
    pub fn list(&self,from:i64,until:i64)->rusqlite::Result<Vec<Point>>{
        let mut q=self.db.prepare("SELECT at,cpu,ram,gpu,down,up,established FROM samples WHERE at>=? AND at<? ORDER BY at DESC LIMIT 1500")?;
        let rows=q.query_map(params![from,until],|r|Ok(Point{at:r.get(0)?,cpu:r.get(1)?,ram:r.get(2)?,gpu:r.get(3)?,down:r.get(4)?,up:r.get(5)?,established:r.get(6)?}))?;
        rows.collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn legacy_samples_do_not_invent_transfers_and_purging_is_atomic(){
        use crate::reports::Slot;
        let mut h=History::open(Connection::open_in_memory().unwrap()).unwrap();
        let mut p=Point{at:100_000,cpu:None,ram:Some(50.),gpu:None,down:Some(2048.),up:Some(5.),established:Some(4)};
        let slots=[Slot{start:0,end:160_000,offset:60},Slot{start:160_000,end:300_000,offset:60}];
        h.configure(7,p.at).unwrap();
        h.save(&p,7).unwrap();
        p.at+=60000;
        p.cpu=Some(0.);
        h.volume.rx=100; h.volume.tx=0; h.volume.duration=2000;
        h.save(&p,7).unwrap();
        let rows=h.report(&slots).unwrap();
        assert_eq!((rows[0].count,rows[0].cpu,rows[0].rx),(1,None,None));
        assert_eq!((rows[1].count,rows[1].cpu,rows[1].rx,rows[1].tx),(1,Some(0.),Some(100),Some(0)));
        assert_eq!(rows[1].observed_ms,2000);
        let compare=h.compare_reports(&slots[1..],&slots[..1]).unwrap();
        assert_eq!((compare.current[0].rx,compare.previous[0].rx),(Some(100),None));
        let csv=String::from_utf8(crate::documents::comparison_csv(&compare)).unwrap();
        let lines:Vec<_>=csv.lines().collect();
        assert_eq!(lines.len(),3);
        assert!(lines[0].starts_with("window,local_start,"));
        assert!(lines[1].starts_with("current,")&&lines[1].ends_with(",100,0,2000"));
        assert!(lines[2].starts_with("previous,")&&lines[2].ends_with(",,,0"));
        h.configure(0,p.at).unwrap();
        assert!(h.report(&slots).unwrap().iter().all(|r|r.count==0));
        assert_eq!(h.db.query_row("SELECT count(*) FROM volumes",[],|r|r.get::<_,usize>(0)).unwrap(),0);
    }
    #[test]
    fn shorter_retention_and_opt_out_delete_snapshots(){
        let mut h=History::open(Connection::open_in_memory().unwrap()).unwrap();
        let mut s=crate::Collector::new().unwrap().sample(false);
        let at=s.point.at;
        assert!(h.set_details(true,at).is_err());
        h.configure(7,at).unwrap();
        h.save_frame(&s,7).unwrap();
        assert_eq!(h.usage(at).unwrap().records,0);
        h.set_details(true,at).unwrap();
        s.point.at+=61_000;
        h.save_frame(&s,7).unwrap();
        let at=s.point.at;
        assert!(h.read_context(at,at).unwrap().is_some());
        h.set_details(false,at).unwrap();
        assert!(h.read_context(at,at).unwrap().is_none());
        assert_eq!(h.list(at-70_000,at+1).unwrap().len(),2);
        h.set_details(true,at).unwrap();
        s.point.at+=61_000;
        h.save_frame(&s,7).unwrap();
        h.configure(0,s.point.at).unwrap();
        assert_eq!(h.usage(s.point.at).unwrap().records,0);
        assert!(!h.usage(s.point.at).unwrap().enabled);
    }
    #[test] fn private_by_default_and_bounded(){
        let mut h=History::open(Connection::open_in_memory().unwrap()).unwrap();
        let mut p=Point{at:100_000,cpu:None,ram:Some(55.),gpu:None,down:Some(22.),up:Some(13.),established:Some(1)};
        assert_eq!(h.retention().unwrap(),0);
        assert!(h.configure(255,p.at).is_err());
        h.configure(7,p.at).unwrap();
        assert_eq!(h.retention().unwrap(),7);
        h.save(&p,0).unwrap();
        assert_eq!(h.list(0,200_000).unwrap().len(),0);
        h.save(&p,1).unwrap();
        p.at+=10_000;
        h.save(&p,1).unwrap();
        assert_eq!(h.list(0,200_000).unwrap().len(),1);
        p.at+=86_400_000;
        h.save(&p,1).unwrap();
        assert_eq!(h.list(0,100_000_000).unwrap().len(),1);
        h.prune(p.at,0).unwrap();
        assert!(h.list(0,100_000_000).unwrap().is_empty());
    }
}
