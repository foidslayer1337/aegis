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
}
impl History {
    pub fn open(db:Connection)->rusqlite::Result<Self>{
        db.execute_batch("PRAGMA secure_delete=ON;
            CREATE TABLE IF NOT EXISTS preferences (id INTEGER PRIMARY KEY CHECK(id=1), days INTEGER NOT NULL);
            CREATE TABLE IF NOT EXISTS samples (
                at INTEGER PRIMARY KEY, cpu REAL, ram REAL, gpu REAL,
                down REAL, up REAL, established INTEGER
            );")?;
        let last=db.query_row("SELECT COALESCE(MAX(at),0) FROM samples",[],|row|row.get(0))?;
        Ok(Self{db,last})
    }
    pub fn retention(&self) -> rusqlite::Result<u8> {
        self.db.query_row("SELECT COALESCE(MAX(days),0) FROM preferences",[],|row|row.get(0))
    }
    pub fn configure(&mut self, days:u8, now:i64)->rusqlite::Result<()> {
        if !matches!(days,0|1|7|30){return Err(rusqlite::Error::InvalidQuery);}
        self.db.execute("INSERT OR REPLACE INTO preferences(id,days) VALUES(1,?)",[days])?;
        self.prune(now,days)
    }
    pub fn save(&mut self,p:&Point,days:u8)->rusqlite::Result<()>{
        if days==0 || (p.at>=self.last && p.at-self.last<60_000) {return Ok(());}
        let tx=self.db.transaction()?;
        tx.execute("DELETE FROM samples WHERE at < ? OR at > ?",params![p.at-i64::from(days)*86_400_000,p.at])?;
        tx.execute("INSERT INTO samples VALUES(?,?,?,?,?,?,?)",params![p.at,p.cpu,p.ram,p.gpu,p.down,p.up,p.established])?;
        tx.commit()?;
        self.last=p.at;
        Ok(())
    }
    pub fn prune(&mut self,now:i64,days:u8)->rusqlite::Result<()>{
        if days==0 {
            self.db.execute("DELETE FROM samples",[])?;
            self.last=0;
        }else{
            self.db.execute("DELETE FROM samples WHERE at < ? OR at > ?",params![now-i64::from(days)*86_400_000, now])?;
        }
        Ok(())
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
