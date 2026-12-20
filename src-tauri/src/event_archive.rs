//! An opt-in local journal of observation counts, without endpoint identifiers.
use rusqlite::{params, Connection, OptionalExtension, Result};
use serde::{Deserialize, Serialize};

const MINUTE: i64 = 60_000;
pub const KINDS: [&str; 8] = ["appeared", "returned", "gateway", "listener", "cpu", "ram", "down", "up"];

#[derive(Debug, Serialize, Deserialize)]
pub struct Entry {
    pub minute: i64,
    pub kind: String,
    pub count: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Archive {
    pub enabled: bool,
    pub entries: Vec<Entry>,
}

pub fn setup(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS event_archive_consent(
        id INTEGER PRIMARY KEY CHECK(id=1), enabled_at INTEGER NOT NULL
    );
    CREATE TABLE IF NOT EXISTS event_archive(
        minute INTEGER NOT NULL, kind INTEGER NOT NULL CHECK(kind BETWEEN 0 AND 7),
        count INTEGER NOT NULL CHECK(count BETWEEN 1 AND 1000000), last_at INTEGER NOT NULL,
        PRIMARY KEY(minute,kind)
    ) WITHOUT ROWID;")
}

fn since(db: &Connection) -> Result<Option<i64>> {
    db.query_row("SELECT enabled_at FROM event_archive_consent WHERE id=1", [], |row| row.get(0)).optional()
}

pub fn enabled(db: &Connection) -> Result<bool> {
    Ok(since(db)?.is_some())
}

fn cutoff(now: i64, days: u8) -> i64 {
    now.saturating_sub(i64::from(days) * 86_400_000)
}

pub fn expire(db: &Connection, now: i64, days: u8) -> Result<()> {
    if days == 0 {
        db.execute_batch("DELETE FROM event_archive; DELETE FROM event_archive_consent;")
    } else {
        let current_minute = now.div_euclid(MINUTE) * MINUTE;
        db.execute("DELETE FROM event_archive WHERE minute<? OR minute>? OR (minute=? AND last_at>?)",
            params![cutoff(now,days),current_minute,current_minute,now])?;
        // A clock correction must never cause new writes to be treated as already consented.
        db.execute("DELETE FROM event_archive_consent WHERE enabled_at>?", [now])?;
        if !enabled(db)? { db.execute("DELETE FROM event_archive", [])?; }
        Ok(())
    }
}

pub fn configure(db: &mut Connection, active: bool, days: u8, now: i64) -> Result<()> {
    if active && days == 0 { return Err(rusqlite::Error::InvalidQuery); }
    let tx = db.transaction()?;
    if active {
        tx.execute("INSERT OR IGNORE INTO event_archive_consent VALUES(1,?)", [now])?;
    } else {
        expire(&tx, now, 0)?;
    }
    tx.commit()
}

pub fn add(db: &mut Connection, at: i64, counts: [u32; 8], days: u8, now: i64) -> Result<()> {
    if days == 0 || !since(db)?.is_some_and(|start| at >= start) {
        return Ok(());
    }
    if at > now || at < now.saturating_sub(120_000) || at < MINUTE ||
        counts.iter().any(|count| *count > 1_000_000) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let minute = at.div_euclid(MINUTE) * MINUTE;
    let tx = db.transaction()?;
    {
        let mut insert = tx.prepare_cached("INSERT INTO event_archive VALUES(?,?,?,?)
            ON CONFLICT(minute,kind) DO UPDATE SET count=MIN(1000000,event_archive.count+excluded.count),
            last_at=excluded.last_at WHERE excluded.last_at>event_archive.last_at")?;
        for (kind, count) in counts.into_iter().enumerate().filter(|(_,count)| *count != 0) {
            insert.execute(params![minute,kind as u8,count,at])?;
        }
    }
    tx.commit()
}

pub fn list(db: &Connection, from: i64, until: i64, days: u8, now: i64) -> Result<Archive> {
    let enabled = days > 0 && enabled(db)?;
    let mut entries = Vec::new();
    if enabled {
        let mut query = db.prepare_cached("SELECT minute,kind,count FROM event_archive
            WHERE minute>=? AND minute<? AND last_at<=? ORDER BY minute DESC, kind LIMIT 12000")?;
        let rows = query.query_map(params![from.max(cutoff(now,days)),until,now], |row| {
            let code = row.get::<_,usize>(1)?;
            let kind = KINDS.get(code).copied().ok_or(rusqlite::Error::InvalidQuery)?;
            Ok(Entry { minute: row.get(0)?, kind: kind.into(), count: row.get(2)? })
        })?;
        entries = rows.collect::<Result<_>>()?;
    }
    Ok(Archive { enabled, entries })
}

pub fn csv(archive: &Archive) -> Vec<u8> {
    use std::fmt::Write;
    let mut output = String::from("minute_unix_ms,kind,count\n");
    for event in &archive.entries {
        let _ = writeln!(output, "{},{},{}", event.minute, event.kind, event.count);
    }
    output.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: i64 = 1_800_000_000_000;

    fn counts(cpu: u32, gateway: u32) -> [u32; 8] { [0,0,gateway,0,cpu,0,0,0] }

    #[test]
    fn consent_is_required_and_old_batches_are_never_backfilled() {
        let mut db = Connection::open_in_memory().unwrap();
        setup(&db).unwrap();
        assert!(configure(&mut db,true,0,NOW).is_err());
        add(&mut db,NOW,counts(1,1),7,NOW).unwrap();
        configure(&mut db,true,7,NOW+1).unwrap();
        add(&mut db,NOW,counts(1,1),7,NOW+2).unwrap();
        assert!(list(&db,NOW,NOW+MINUTE,7,NOW+2).unwrap().entries.is_empty());
        add(&mut db,NOW+1,counts(1,3),7,NOW+2).unwrap();
        add(&mut db,NOW+1,counts(1,3),7,NOW+2).unwrap();
        add(&mut db,NOW+2,counts(1,2),7,NOW+2).unwrap();
        let data = list(&db,NOW,NOW+MINUTE,7,NOW+2).unwrap();
        assert!(data.enabled);
        assert_eq!(data.entries.iter().map(|e|(e.kind.as_str(),e.count)).collect::<Vec<_>>(), vec![("gateway",5),("cpu",2)]);
        assert_eq!(String::from_utf8(csv(&data)).unwrap(),format!("minute_unix_ms,kind,count\n{NOW},gateway,5\n{NOW},cpu,2\n"));
        assert!(list(&db,NOW+MINUTE,NOW+2*MINUTE,7,NOW+2).unwrap().entries.is_empty());
        configure(&mut db,false,7,NOW+3).unwrap();
        assert!(!enabled(&db).unwrap());
        assert_eq!(db.query_row("SELECT count(*) FROM event_archive",[],|row|row.get::<_,u32>(0)).unwrap(),0);
    }

    #[test]
    fn file_reopens_and_retention_excludes_expired_data() {
        let path = std::env::temp_dir().join(format!("aegis-events-test-{}-{}.sqlite3",std::process::id(),crate::epoch()));
        let mut db = Connection::open(&path).unwrap();
        setup(&db).unwrap();
        configure(&mut db,true,7,NOW).unwrap();
        add(&mut db,NOW,counts(1,0),7,NOW).unwrap();
        drop(db);
        let db = Connection::open(&path).unwrap();
        assert_eq!(list(&db,NOW,NOW+MINUTE,7,NOW+1).unwrap().entries.len(),1);
        assert!(list(&db,NOW,NOW+MINUTE,1,NOW+86_400_001).unwrap().entries.is_empty());
        expire(&db,NOW+86_400_001,1).unwrap();
        assert_eq!(db.query_row("SELECT count(*) FROM event_archive",[],|row|row.get::<_,u32>(0)).unwrap(),0);
        expire(&db,NOW,0).unwrap();
        assert!(!enabled(&db).unwrap());
        drop(db);
        std::fs::remove_file(path).unwrap();
    }
}
