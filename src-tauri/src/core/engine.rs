use crate::{epoch, history::History, reports::Slot, Collector, Snapshot};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    fs::{File, OpenOptions},
    io,
    net::IpAddr,
    path::Path,
};

pub type Answer<T> = Result<T, String>;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub interval: u8,
    pub eco: bool,
}

impl Profile {
    pub fn cadence(self) -> Answer<u64> {
        if !matches!(self.interval, 2 | 5 | 10) {
            return Err("Invalid background sampling interval".into());
        }
        Ok(u64::from(self.interval.max(if self.eco { 5 } else { 2 })))
    }
}

#[derive(Clone, Copy, Deserialize, Serialize)]
pub struct Status {
    pub background: bool,
    pub cadence: Option<u64>,
    pub eco: bool,
}

impl Status {
    pub const DESKTOP: Self = Self {
        background: false,
        cadence: None,
        eco: false,
    };
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Request {
    Status,
    Stop,
    Read(bool, bool),
    History(i64, i64),
    Archive(i64, i64),
    SetArchive(bool),
    RecordArchive(i64, [u32; 8]),
    Configure(u8),
    Report(Vec<Slot>),
    CompareReports(Vec<Slot>, Vec<Slot>),
    Usage,
    Details(bool),
    Minute(i64),
    DeviceSettings,
    ConfigureDevices(u8, bool),
    ListDevices(String, u32),
    DeviceTimeline(String, String),
    DeviceHistoryCsv,
    RecentNeighbor(String, IpAddr),
}

impl Request {
    fn validate(&self) -> Answer<()> {
        match self {
            Self::History(from, until) | Self::Archive(from, until)
                if *from < 0 || until <= from || until - from > 90_000_000 =>
            {
                Err("Invalid date range".into())
            }
            Self::Minute(at) if *at < 0 => Err("Invalid time".into()),
            Self::Report(slots) if !Slot::valid(slots) => Err("Invalid time window".into()),
            Self::CompareReports(current, previous) if !Slot::valid_pair(current, previous) => {
                Err("Invalid comparison windows".into())
            }
            Self::RecentNeighbor(adapter, _) if adapter.is_empty() || adapter.len() > 1024 => {
                Err("Invalid interface".into())
            }
            _ => Ok(()),
        }
    }
}

#[derive(Serialize)]
struct Frame {
    sample: Snapshot,
    retention: Option<u8>,
    archive_enabled: bool,
    core: Option<Status>,
}

pub struct Engine {
    source: Answer<Collector>,
    store: Answer<History>,
    latest: Option<Answer<Frame>>,
    // Both desktop and core must hold the same OS lock before opening SQLite.
    // Keeping the lock file in place avoids separate inodes during a handoff.
    _lock: File,
}

fn text(error: impl ToString) -> String {
    error.to_string()
}

fn value(item: impl Serialize) -> Answer<Value> {
    serde_json::to_value(item).map_err(text)
}

pub(super) fn private_file() -> OpenOptions {
    let mut options = OpenOptions::new();
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    options
}

pub(super) fn profile_lock(dir: &Path, name: &str) -> io::Result<File> {
    let lock = private_file()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(name))?;
    lock.try_lock().map_err(io::Error::from)?;
    Ok(lock)
}

impl Engine {
    pub fn open(dir: &Path) -> Answer<Self> {
        std::fs::create_dir_all(dir).map_err(text)?;
        let lock = profile_lock(dir, "sampler.lock")
            .map_err(|error| format!("Could not acquire sampler lock: {error}"))?;

        let store = Connection::open(dir.join("metrics.sqlite3"))
            .and_then(|db| {
                let mut store = History::open(db)?;
                let days = store.retention()?;
                if !matches!(days, 0 | 1 | 7 | 30) {
                    return Err(rusqlite::Error::InvalidQuery);
                }
                store.prune(epoch(), days)?;
                Ok(store)
            })
            .map_err(text);
        Ok(Self {
            source: Collector::new(),
            store,
            latest: None,
            _lock: lock,
        })
    }

    fn sample(&mut self, reset: bool, eco: bool, core: Option<Status>) -> Answer<Frame> {
        let mut sample = self
            .source
            .as_mut()
            .map_err(|error| error.clone())?
            .sample_with_profile(reset, eco);
        if let Ok(db) = &mut self.store {
            if let Err(error) = db.capture_devices(&sample.lan, epoch()) {
                sample.errors.push(format!("Device history: {error}"));
            }
        }
        let retention = match &mut self.store {
            Ok(db) => match db.retention() {
                Ok(days) => {
                    if days > 0 {
                        db.volume.update(sample.point.at, &sample.adapters, reset);
                        if !reset {
                            if let Err(error) = db.save_frame(&sample, days) {
                                sample.errors.push(format!("SQLite: {error}"));
                            }
                        }
                    }
                    Some(days)
                }
                Err(error) => {
                    sample.errors.push(format!("SQLite: {error}"));
                    None
                }
            },
            Err(error) => {
                sample.errors.push(format!("SQLite: {error}"));
                None
            }
        };
        let archive_enabled = match &self.store {
            Ok(db) if retention.is_some_and(|days| days > 0) => match db.archive_enabled() {
                Ok(enabled) => enabled,
                Err(error) => {
                    sample.errors.push(format!("Event archive: {error}"));
                    false
                }
            },
            _ => false,
        };
        Ok(Frame {
            sample,
            retention,
            archive_enabled,
            core,
        })
    }

    pub fn background_sample(&mut self, status: Status) {
        self.latest = Some(self.sample(self.latest.is_none(), status.eco, Some(status)));
    }

    pub fn check_ready(&self) -> Answer<()> {
        self.source.as_ref().map_err(Clone::clone)?;
        self.read_store()?;
        Ok(())
    }

    fn read_store(&self) -> Answer<&History> {
        self.store.as_ref().map_err(Clone::clone)
    }

    fn write_store(&mut self) -> Answer<&mut History> {
        self.store.as_mut().map_err(|error| error.clone())
    }

    pub fn handle(&mut self, request: Request, status: Status) -> Answer<Value> {
        request.validate()?;
        let now = epoch();
        match request {
            Request::Status => value(status),
            Request::Stop => Err("This sampler is controlled by the desktop".into()),
            Request::Read(_, _) if status.background => match &self.latest {
                Some(Ok(frame)) => value(frame),
                Some(Err(error)) => Err(error.clone()),
                None => Err("Waiting for the first background sample".into()),
            },
            Request::Read(reset, eco) => value(self.sample(reset, eco, None)?),
            Request::History(from, until) => {
                value(self.read_store()?.list(from, until).map_err(text)?)
            }
            Request::Archive(from, until) => {
                value(self.read_store()?.archive(from, until, now).map_err(text)?)
            }
            Request::SetArchive(enabled) => value(
                self.write_store()?
                    .set_archive(enabled, now)
                    .map_err(text)?,
            ),
            Request::RecordArchive(at, counts) => value(
                self.write_store()?
                    .record_archive(at, counts, now)
                    .map_err(text)?,
            ),
            Request::Configure(days) => {
                value(self.write_store()?.configure(days, now).map_err(text)?)
            }
            Request::Report(slots) => value(self.read_store()?.report(&slots).map_err(text)?),
            Request::CompareReports(current, previous) => value(
                self.write_store()?
                    .compare_reports(&current, &previous)
                    .map_err(text)?,
            ),
            Request::Usage => value(self.read_store()?.usage(now).map_err(text)?),
            Request::Details(enabled) => value(
                self.write_store()?
                    .set_details(enabled, now)
                    .map_err(text)?,
            ),
            Request::Minute(at) => value(self.read_store()?.read_context(at, now).map_err(text)?),
            Request::DeviceSettings => value(
                self.read_store()?
                    .device_history_settings(now)
                    .map_err(text)?,
            ),
            Request::ConfigureDevices(days, clear) => value(
                self.write_store()?
                    .configure_devices(days, clear, now)
                    .map_err(text)?,
            ),
            Request::ListDevices(query, page) => value(
                self.read_store()?
                    .list_devices(&query, page, now)
                    .map_err(text)?,
            ),
            Request::DeviceTimeline(adapter, mac) => value(
                self.read_store()?
                    .device_timeline(&adapter, &mac, now)
                    .map_err(text)?,
            ),
            Request::DeviceHistoryCsv => {
                value(self.read_store()?.device_history_csv(now).map_err(text)?)
            }
            Request::RecentNeighbor(adapter, ip) => value(
                self.source
                    .as_ref()
                    .map_err(Clone::clone)?
                    .has_recent_neighbor(&adapter, ip),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_tick_writes_history_and_attach_reads_without_resetting() {
        let dir =
            std::env::temp_dir().join(format!("aegis-engine-{}-{}", std::process::id(), epoch()));
        std::fs::create_dir(&dir).unwrap();
        {
            let mut engine = Engine::open(&dir).unwrap();
            let status = Status {
                background: true,
                cadence: Some(2),
                eco: false,
            };
            engine.handle(Request::Configure(1), status).unwrap();
            let start = epoch();
            engine.background_sample(status);
            std::thread::sleep(std::time::Duration::from_millis(330));
            engine.background_sample(status);
            let attached = engine.handle(Request::Read(true, true), status).unwrap();
            let reread = engine.handle(Request::Read(false, false), status).unwrap();
            assert_eq!(attached, reread);
            assert_eq!(attached["core"]["cadence"], 2);
            let stored = engine
                .handle(Request::History(start, epoch() + 1), status)
                .unwrap();
            assert!(!stored.as_array().unwrap().is_empty());
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
