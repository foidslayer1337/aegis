mod diag;

use super::{Bytes, Frame, Row};
use crate::{sockets::Tables, Process};
use std::{
    collections::{hash_map::Entry, HashMap},
    net::SocketAddr,
    time::{Duration, Instant},
};

#[derive(Clone, Hash, PartialEq, Eq)]
struct Flow {
    inode: u64,
    local: SocketAddr,
    remote: SocketAddr,
}

#[derive(Clone, Hash, PartialEq, Eq)]
struct SocketKey {
    flow: Flow,
    cookie: [u32; 2],
}

#[derive(Clone)]
struct Counter {
    key: SocketKey,
    bytes: Bytes,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
struct Owner {
    pid: u32,
    started: u64,
}

#[derive(Default)]
pub(crate) struct Monitor {
    previous: Option<(Instant, i64)>,
    counters: HashMap<SocketKey, (Option<Owner>, Bytes)>,
}

impl Bytes {
    fn delta(self, previous: Self) -> Option<Self> {
        Some(Self {
            rx: self.rx.checked_sub(previous.rx)?,
            tx: self.tx.checked_sub(previous.tx)?,
        })
    }

    fn add(&mut self, next: Self) {
        self.rx = self.rx.saturating_add(next.rx);
        self.tx = self.tx.saturating_add(next.tx);
    }
}

impl Monitor {
    pub(crate) fn read(
        &mut self,
        tables: &Tables,
        processes: &[Process],
        at: i64,
        reset: bool,
    ) -> Frame {
        let counters = diag::sample();
        match counters {
            Ok((examined, counters, error)) => Frame {
                error,
                ..self.update(
                    tables,
                    processes,
                    examined,
                    counters,
                    Instant::now(),
                    at,
                    reset,
                )
            },
            Err(error) => {
                *self = Self::default();
                Frame {
                    error: Some(error.to_string()),
                    ..Frame::empty("unavailable", at)
                }
            }
        }
    }

    fn update(
        &mut self,
        tables: &Tables,
        processes: &[Process],
        examined: usize,
        counters: Vec<Counter>,
        now: Instant,
        at: i64,
        reset: bool,
    ) -> Frame {
        let processes: HashMap<_, _> = processes.iter().map(|p| (p.pid, p)).collect();
        let mut owners = HashMap::new();
        if tables.tcp_complete() {
            for socket in tables
                .sockets
                .iter()
                .filter(|s| s.protocol == "TCP" && s.state == "ESTABLISHED")
            {
                let (Some(inode), Ok(local), Some(remote)) = (
                    socket.inode,
                    socket.local.parse(),
                    socket.remote.as_deref().and_then(|s| s.parse().ok()),
                ) else {
                    continue;
                };
                let flow = Flow {
                    inode,
                    local,
                    remote,
                };
                let owner = socket
                    .pid
                    .filter(|_| !tables.shared_inodes.contains(&inode))
                    .and_then(|pid| processes.get(&pid))
                    .filter(|p| p.started > 0)
                    .map(|p| Owner {
                        pid: p.pid,
                        started: p.started,
                    });
                match owners.entry(flow) {
                    Entry::Vacant(slot) => {
                        slot.insert(owner);
                    }
                    Entry::Occupied(mut slot) => {
                        slot.insert(None);
                    }
                }
            }
        }
        let interval = self
            .previous
            .filter(|(_, previous)| !reset && (0..30_000).contains(&at.saturating_sub(*previous)))
            .and_then(|(previous, _)| now.checked_duration_since(previous))
            .filter(|gap| (Duration::from_millis(100)..Duration::from_secs(30)).contains(gap));
        let mut frame = Frame {
            examined,
            ..Frame::empty(
                if interval.is_some() {
                    "ready"
                } else {
                    "baseline"
                },
                at,
            )
        };
        let mut rows: HashMap<Owner, Row> = HashMap::new();
        let mut current = HashMap::with_capacity(counters.len());
        // A dump can contain duplicate rows while sockets are changing.
        for value in counters {
            let owner = owners.get(&value.key.flow).copied().flatten();
            match current.entry(value.key) {
                Entry::Vacant(entry) => {
                    entry.insert(Some((owner, value.bytes)));
                }
                Entry::Occupied(mut entry) => {
                    entry.insert(None);
                }
            }
        }
        let current: HashMap<_, _> = current
            .into_iter()
            .filter_map(|(key, value)| value.map(|value| (key, value)))
            .collect();
        if let Some(interval) = interval {
            frame.interval_ms = interval.as_millis() as u64;
            for (key, &(owner, bytes)) in &current {
                let Some(&(old_owner, previous)) = self.counters.get(key) else {
                    continue;
                };
                if owner != old_owner {
                    continue;
                }
                let Some(delta) = bytes.delta(previous) else {
                    continue;
                };
                frame.comparable += 1;
                if let Some(owner) = owner {
                    let row = rows.entry(owner).or_insert_with(|| Row {
                        pid: owner.pid,
                        started: owner.started,
                        name: processes[&owner.pid].name.chars().take(128).collect(),
                        bytes: Bytes::default(),
                        sockets: 0,
                    });
                    row.bytes.add(delta);
                    row.sockets += 1;
                } else {
                    frame
                        .unassigned
                        .get_or_insert_with(Bytes::default)
                        .add(delta);
                }
            }
        }
        frame.rows = rows.into_values().collect();
        frame.rows.sort_unstable_by_key(|r| {
            (
                std::cmp::Reverse(r.bytes.rx.saturating_add(r.bytes.tx)),
                r.pid,
            )
        });
        frame.limited = frame.rows.len() > 128;
        frame.rows.truncate(128);
        self.previous = Some((now, at));
        self.counters = current;
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sockets::Socket;

    fn observations(shared: bool) -> (Tables, Counter, Process) {
        let local = "127.0.0.1:31000";
        let remote = "127.0.0.1:31001";
        let socket = Socket {
            protocol: "TCP",
            local: local.into(),
            remote: Some(remote.into()),
            state: "ESTABLISHED",
            pid: Some(42),
            inode: Some(9),
            observed_ms: None,
        };
        let mut tables = Tables {
            sockets: vec![socket],
            ..Tables::default()
        };
        if shared {
            tables.shared_inodes.insert(9);
        }
        let counter = Counter {
            key: SocketKey {
                flow: Flow {
                    inode: 9,
                    local: local.parse().unwrap(),
                    remote: remote.parse().unwrap(),
                },
                cookie: [5, 9],
            },
            bytes: Bytes { rx: 800, tx: 600 },
        };
        let process = Process {
            pid: 42,
            name: "example".into(),
            memory: 0,
            cpu: None,
            started: 355,
        };
        (tables, counter, process)
    }

    #[test]
    fn stable_socket_attributes_only_the_delta_and_reused_pid_starts_again() {
        let (tables, mut counter, mut process) = observations(false);
        let start = Instant::now();
        let mut monitor = Monitor::default();
        for sec in 0..4 {
            if sec == 2 {
                process.started += 1;
            }
            let frame = monitor.update(
                &tables,
                std::slice::from_ref(&process),
                1,
                vec![counter.clone()],
                start + Duration::from_secs(sec),
                2000 + sec as i64 * 1000,
                false,
            );
            if sec == 1 || sec == 3 {
                assert_eq!(frame.rows.len(), 1);
                assert_eq!(frame.rows[0].started, process.started);
                assert_eq!(frame.rows[0].bytes, Bytes { rx: 20, tx: 5 });
            } else {
                assert!(frame.rows.is_empty());
            }
            counter.bytes.add(Bytes { rx: 20, tx: 5 });
        }
    }

    #[test]
    fn shared_sockets_stay_unassigned_and_replaced_or_duplicate_counters_do_not_count() {
        let (tables, mut counter, process) = observations(true);
        let start = Instant::now();
        let mut monitor = Monitor::default();
        for sec in 0..5 {
            if sec == 2 {
                counter.key.cookie[0] += 1;
            }
            let samples = if sec == 3 {
                vec![counter.clone(), counter.clone()]
            } else {
                vec![counter.clone()]
            };
            let frame = monitor.update(
                &tables,
                std::slice::from_ref(&process),
                samples.len(),
                samples,
                start + Duration::from_secs(sec),
                5000 + sec as i64 * 1000,
                false,
            );
            assert!(frame.rows.is_empty());
            assert_eq!(
                frame.unassigned,
                (sec == 1).then_some(Bytes { rx: 15, tx: 9 })
            );
            counter.bytes.add(Bytes { rx: 15, tx: 9 });
        }
    }
}
