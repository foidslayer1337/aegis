//! Opt-in summaries of the local OS neighbor cache. Historical rows hold no IPs.
use crate::lan::Lan;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
const CADENCE: i64 = 60_000;
const CAP: i64 = 12_000;
pub const PAGE: u32 = 24;

#[derive(Serialize, Deserialize)]
pub struct Settings {
    days: u8,
    buckets: i64,
    oldest: Option<i64>,
    capacity: i64,
}

#[derive(Serialize, Deserialize)]
pub struct Summary {
    adapter: String,
    mac: String,
    first: i64,
    last: i64,
    observations: i64,
    partial: i64,
}

#[derive(Serialize, Deserialize)]
pub struct Page {
    rows: Vec<Summary>,
    more: bool,
}

#[derive(Serialize, Deserialize)]
pub struct Bucket {
    hour: i64,
    first: i64,
    last: i64,
    observations: u32,
    partial: u32,
}

pub struct Archive {
    days: u8,
    after: i64,
    last_read: Option<i64>,
}

fn valid_days(days: u8) -> bool {
    matches!(days, 0 | 1 | 7 | 30)
}

fn since(now: i64, days: u8) -> i64 {
    now.saturating_sub(i64::from(days) * DAY)
}

fn expire(db: &Connection, now: i64, days: u8) -> rusqlite::Result<()> {
    db.execute("DELETE FROM device_observations WHERE first_at < ? OR last_at > ?",
        params![since(now, days), now])?;
    Ok(())
}

fn cap(db: &Connection) -> rusqlite::Result<()> {
    // Drop whole oldest buckets. Truncate deterministically when several share an hour.
    db.execute("DELETE FROM device_observations WHERE rowid IN (
        SELECT rowid FROM device_observations ORDER BY last_at DESC, rowid DESC LIMIT -1 OFFSET ?
    )", [CAP])?;
    Ok(())
}

impl Archive {
    pub fn open(db: &Connection, now: i64) -> rusqlite::Result<Self> {
        db.execute_batch("CREATE TABLE IF NOT EXISTS device_history_preferences (
            id INTEGER PRIMARY KEY CHECK(id=1), days INTEGER NOT NULL CHECK(days IN (0,1,7,30)),
            after INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS device_observations (
            adapter TEXT NOT NULL, mac TEXT NOT NULL, hour INTEGER NOT NULL, first_at INTEGER NOT NULL,
            last_at INTEGER NOT NULL, observations INTEGER NOT NULL, partial INTEGER NOT NULL,
            PRIMARY KEY (adapter, mac, hour)
        );
        CREATE INDEX IF NOT EXISTS device_observations_last ON device_observations(last_at);")?;
        let (days, after) = db.query_row(
            "SELECT COALESCE(MAX(days),0), COALESCE(MAX(after),0) FROM device_history_preferences",
            [], |r| Ok((r.get(0)?, r.get::<_, i64>(1)?)))?;
        if days > 0 { expire(db, now, days)?; cap(db)?; }
        Ok(Self {days, after: after.min(now), last_read: None})
    }

    pub fn settings(&self, db: &Connection, now: i64) -> rusqlite::Result<Settings> {
        db.query_row("SELECT COUNT(*), MIN(first_at) FROM device_observations
            WHERE first_at>=? AND last_at<=?", params![since(now,self.days), now], |r|
            Ok(Settings {days:self.days, buckets:r.get(0)?, oldest:r.get(1)?, capacity:CAP}))
    }

    pub fn configure(&mut self, db: &mut Connection, days: u8, clear: bool, now: i64)
        -> rusqlite::Result<Settings> {
        if !valid_days(days) { return Err(rusqlite::Error::InvalidQuery); }
        let reset = days == 0 || self.days == 0 || clear;
        let after = if reset { now } else { self.after.min(now) };
        let tx = db.transaction()?;
        tx.execute("INSERT OR REPLACE INTO device_history_preferences VALUES (1, ?, ?)",
            params![days, after])?;
        if days == 0 || clear { tx.execute("DELETE FROM device_observations", [])?; }
        else { expire(&tx, now, days)?; }
        tx.commit()?;
        self.days = days;
        self.after = after;
        if reset { self.last_read = None; }
        self.settings(db, now)
    }

    pub fn capture(&mut self, db: &mut Connection, lan: &Lan, now: i64) -> rusqlite::Result<()> {
        if self.days == 0 || lan.at <= 0 || lan.at > now ||
            self.last_read.is_some_and(|last| last <= lan.at && lan.at - last < CADENCE) {
            return Ok(());
        }
        let after = self.after.min(now);
        let tx = db.transaction()?;
        expire(&tx, now, self.days)?;
        if lan.at > after && lan.neighbors_ok {
            let devices: BTreeSet<_> = lan.neighbors.iter().map(|n| (&n.adapter, &n.mac)).collect();
            let partial = lan.limited || lan.neighbors_partial;
            let hour = lan.at.div_euclid(HOUR) * HOUR;
            let mut upsert = tx.prepare_cached("INSERT INTO device_observations VALUES (?, ?, ?, ?, ?, 1, ?)
                ON CONFLICT(adapter,mac,hour) DO UPDATE SET last_at=excluded.last_at,
                    observations=observations+1, partial=partial+excluded.partial
                WHERE excluded.last_at > device_observations.last_at")?;
            for (adapter, mac) in devices {
                upsert.execute(params![adapter, mac, hour, lan.at, lan.at, partial])?;
            }
        }
        cap(&tx)?;
        tx.commit()?;
        self.after = after;
        self.last_read = Some(lan.at);
        Ok(())
    }

    pub fn list(&self, db: &Connection, query: &str, page: u32, now: i64)
        -> rusqlite::Result<Page> {
        if self.days == 0 { return Ok(Page {rows: vec![], more: false}); }
        if query.len() > 512 || page > CAP as u32 / PAGE {
            return Err(rusqlite::Error::InvalidQuery);
        }
        let mut stmt = db.prepare_cached("SELECT adapter,mac,MIN(first_at),MAX(last_at),
            SUM(observations),SUM(partial) FROM device_observations WHERE first_at>=? AND last_at<=?
            AND (instr(lower(adapter),lower(?3))>0 OR instr(lower(mac),lower(?3))>0)
            GROUP BY adapter,mac ORDER BY MAX(last_at) DESC, adapter,mac LIMIT ?4 OFFSET ?5")?;
        let rows = stmt.query_map(params![since(now,self.days),now,query,PAGE+1,page*PAGE], |r|
            Ok(Summary {adapter:r.get(0)?,mac:r.get(1)?,first:r.get(2)?,last:r.get(3)?,
                observations:r.get(4)?,partial:r.get(5)?}))?;
        let mut rows = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        let more = rows.len() > PAGE as usize;
        rows.truncate(PAGE as usize);
        Ok(Page {rows, more})
    }

    pub fn timeline(&self, db: &Connection, adapter: &str, mac: &str, now: i64)
        -> rusqlite::Result<Vec<Bucket>> {
        if self.days == 0 { return Ok(vec![]); }
        if adapter.len() > 1024 || mac.len() != 17 { return Err(rusqlite::Error::InvalidQuery); }
        let mut stmt = db.prepare_cached("SELECT hour,first_at,last_at,observations,partial
            FROM device_observations WHERE adapter=? AND mac=? AND first_at>=? AND last_at<=?
            ORDER BY hour DESC LIMIT 72")?;
        let rows = stmt.query_map(params![adapter,mac,since(now,self.days),now], |r|
            Ok(Bucket {hour:r.get(0)?,first:r.get(1)?,last:r.get(2)?,
                observations:r.get(3)?,partial:r.get(4)?}))?;
        rows.collect()
    }

    pub fn csv(&self, db: &Connection, now: i64) -> rusqlite::Result<Vec<u8>> {
        if self.days == 0 { return Ok(vec![]); }
        let mut stmt = db.prepare_cached("SELECT utc_day,COUNT(*),SUM(observations),SUM(partial) FROM (
            SELECT hour/?1 AS utc_day,adapter,mac,SUM(observations) AS observations,SUM(partial) AS partial
            FROM device_observations WHERE first_at>=?2 AND last_at<=?3 GROUP BY utc_day,adapter,mac
        ) GROUP BY utc_day ORDER BY utc_day")?;
        let rows = stmt.query_map(params![DAY,since(now,self.days),now], |r|
            Ok((r.get::<_,i64>(0)?, r.get::<_,u32>(1)?, r.get::<_,i64>(2)?, r.get::<_,i64>(3)?)))?;
        let mut csv = String::new();
        for row in rows {
            use std::fmt::Write as _;
            let (day, devices, observations, partial) = row?;
            if csv.is_empty() {
                csv.push_str("utc_day_start_unix_ms,observed_devices,observations,partial_observations\n");
            }
            let _ = writeln!(csv, "{},{devices},{observations},{partial}", day * DAY);
        }
        Ok(csv.into_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lan::Neighbor;

    fn sample(at:i64,partial:bool)->Lan {
        let neighbors = ["192.0.2.1","2001:db8::1"].map(|ip| Neighbor{
            ip:ip.parse().unwrap(), adapter:"test-interface".into(),
            mac:"02:00:00:00:00:01".into(), state:"cached",
        }).into();
        Lan{at,neighbors,neighbors_ok:true,neighbors_partial:partial,..Lan::default()}
    }

    #[test]
    fn captures_only_after_consent_and_deduplicates_an_os_read_across_restart() {
        let mut db=Connection::open_in_memory().unwrap();
        let start=DAY*40;
        let mut archive=Archive::open(&db,start).unwrap();
        archive.capture(&mut db,&sample(start,false),start).unwrap();
        assert_eq!(archive.settings(&db,start).unwrap().buckets,0);
        assert!(archive.configure(&mut db,2,false,start).is_err());
        archive.configure(&mut db,7,false,start).unwrap();
        archive.capture(&mut db,&sample(start,false),start).unwrap();
        assert!(archive.list(&db,"",0,start).unwrap().rows.is_empty());

        let first=start+CADENCE;
        archive.capture(&mut db,&sample(first,true),first).unwrap();
        let mut archive=Archive::open(&db,first).unwrap();
        archive.capture(&mut db,&sample(first,true),first).unwrap();
        let later=first+CADENCE;
        let failed=Lan{at:later,..Lan::default()};
        archive.capture(&mut db,&failed,later).unwrap();
        let list=archive.list(&db,"00:01",0,later).unwrap();
        assert_eq!(list.rows.len(),1);
        let device=&list.rows[0];
        assert_eq!((device.first,device.last,device.observations,device.partial),(first,first,1,1));
        assert!(archive.list(&db,"%",0,later).unwrap().rows.is_empty());
        let hours=archive.timeline(&db,&device.adapter,&device.mac,later).unwrap();
        assert_eq!(hours.len(),1);
        assert_eq!((hours[0].first,hours[0].last,hours[0].observations),(first,first,1));

        archive.configure(&mut db,7,true,later).unwrap();
        assert!(archive.csv(&db,later).unwrap().is_empty());
        archive.capture(&mut db,&sample(later,false),later).unwrap();
        assert!(archive.list(&db,"",0,later).unwrap().rows.is_empty());
        let fresh=later+CADENCE;
        archive.capture(&mut db,&sample(fresh,false),fresh).unwrap();
        assert_eq!(archive.settings(&db,fresh).unwrap().buckets,1);
        archive.configure(&mut db,0,false,fresh).unwrap();
        assert_eq!(Archive::open(&db,fresh).unwrap().settings(&db,fresh).unwrap().buckets,0);
    }

    #[test]
    fn cutoff_filters_inactive_storage_and_csv_counts_each_identity_once_per_day() {
        let mut db=Connection::open_in_memory().unwrap();
        let start=DAY*40;
        let mut archive=Archive::open(&db,start).unwrap();
        archive.configure(&mut db,1,false,start).unwrap();
        let first=start+CADENCE;
        let last=first+HOUR;
        archive.capture(&mut db,&sample(first,false),first).unwrap();
        archive.capture(&mut db,&sample(last,true),last).unwrap();
        assert_eq!(archive.list(&db,"test-interface",0,last).unwrap().rows[0].observations,2);
        let csv=String::from_utf8(archive.csv(&db,last).unwrap()).unwrap();
        assert_eq!(csv.lines().nth(1),Some(format!("{start},1,2,1").as_str()));
        assert!(!csv.contains("test-interface")&&!csv.contains("02:00")&&!csv.contains("192.0.2.1"));
        let later=first+DAY+1;
        assert_eq!(archive.settings(&db,later).unwrap().buckets,1);
        let remaining=archive.list(&db,"",0,later).unwrap();
        assert_eq!((remaining.rows[0].first,remaining.rows[0].observations),(last,1));
        assert_eq!(Archive::open(&db,later).unwrap().settings(&db,later).unwrap().buckets,1);
    }

    #[test]
    fn trims_to_capacity_and_pages_deterministically() {
        let mut db=Connection::open_in_memory().unwrap();
        let start=DAY*40;
        let mut archive=Archive::open(&db,start).unwrap();
        archive.configure(&mut db,7,false,start).unwrap();
        db.execute("WITH RECURSIVE items(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM items WHERE n<=?1)
            INSERT INTO device_observations SELECT 'adapter',printf('%017d',n),?2,?2,?2,1,0 FROM items",
            params![CAP,start]).unwrap();
        let reopened=Archive::open(&db,start).unwrap();
        assert_eq!(reopened.settings(&db,start).unwrap().buckets,CAP);
        let first=reopened.list(&db,"adapter",0,start).unwrap();
        let second=reopened.list(&db,"adapter",1,start).unwrap();
        assert!(first.more&&second.more);
        assert_eq!(first.rows.len(),PAGE as usize);
        assert!(first.rows.last().unwrap().mac<second.rows[0].mac);
    }
}
