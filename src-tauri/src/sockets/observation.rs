use super::{Socket, Tables};
use std::{
    collections::{hash_map::Entry, HashMap},
    time::{Duration, Instant},
};

const MAX_GAP: Duration = Duration::from_secs(30);

#[derive(PartialEq, Eq, Hash)]
struct Key {
    local: String,
    remote: String,
    pid: Option<u32>,
    process_started: Option<u64>,
    inode: Option<u64>,
}

impl Key {
    fn of(socket: &Socket, process_started: &impl Fn(u32) -> Option<u64>) -> Option<Self> {
        if socket.protocol != "TCP" || socket.state != "ESTABLISHED" {
            return None;
        }
        Some(Self {
            local: socket.local.clone(),
            remote: socket.remote.as_ref()?.clone(),
            pid: socket.pid,
            process_started: socket.pid.and_then(process_started),
            inode: socket.inode,
        })
    }
}

struct Observation {
    first: Instant,
    row: usize,
}

#[derive(Default)]
pub(crate) struct TcpObservation {
    previous: Option<(Instant, i64)>,
    active: HashMap<Key, Option<Observation>>,
}

impl TcpObservation {
    pub(crate) fn update(
        &mut self,
        tables: &mut Tables,
        now: Instant,
        wall_ms: i64,
        reset: bool,
        process_started: impl Fn(u32) -> Option<u64>,
    ) {
        if !tables.tcp_complete() {
            self.previous = None;
            self.active.clear();
            return;
        }

        // The wall clock also detects a long suspend when the monotonic clock stops.
        let continuous = self.previous.is_some_and(|(previous, wall)| {
            now.checked_duration_since(previous).is_some_and(|gap| gap < MAX_GAP)
                && (0..MAX_GAP.as_millis() as i64).contains(&wall_ms.saturating_sub(wall))
        });
        if reset || !continuous {
            self.active.clear();
        }
        self.previous = Some((now, wall_ms));

        let mut current = HashMap::with_capacity(self.active.len());
        for row in 0..tables.sockets.len() {
            let Some(key) = Key::of(&tables.sockets[row], &process_started) else {
                continue;
            };
            let first = self.active.get(&key)
                .and_then(Option::as_ref)
                .map_or(now, |observation| observation.first);
            match current.entry(key) {
                Entry::Vacant(entry) => {
                    entry.insert(Some(Observation { first, row }));
                    tables.sockets[row].observed_ms = Some(now.duration_since(first).as_millis() as u64);
                }
                Entry::Occupied(mut entry) => {
                    // Duplicate identities cannot be correlated with a specific row.
                    if let Some(duplicate) = entry.get_mut().take() {
                        tables.sockets[duplicate.row].observed_ms = None;
                    }
                }
            }
        }
        self.active = current;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tcp() -> Socket {
        Socket {
            protocol: "TCP",
            local: "127.0.0.1:50000".into(),
            remote: Some("127.0.0.1:443".into()),
            state: "ESTABLISHED",
            pid: Some(5),
            inode: Some(7),
            observed_ms: None,
        }
    }

    fn read(
        tracker: &mut TcpObservation,
        clock: (Instant, i64),
        sockets: Vec<Socket>,
        errors: &[&str],
        reset: bool,
        process_started: u64,
    ) -> Vec<Option<u64>> {
        let mut tables = Tables { sockets, errors: errors.iter().map(|error| error.to_string()).collect(), ..Default::default() };
        tracker.update(&mut tables, clock.0, clock.1, reset, |_| Some(process_started));
        tables.sockets.into_iter().map(|socket| socket.observed_ms).collect()
    }

    #[test]
    fn counts_established_tcp_and_resets_after_disappearance_or_a_state_change() {
        let mut tracker = TcpObservation::default();
        let start = Instant::now();
        let clock = |sec| (start + Duration::from_secs(sec), sec as i64 * 1_000);
        let udp = Socket { protocol: "UDP", ..tcp() };
        let closing = Socket { state: "CLOSE_WAIT", ..tcp() };
        assert_eq!(read(&mut tracker, clock(0), vec![tcp(), udp], &[], false, 1), [Some(0), None]);
        assert_eq!(read(&mut tracker, clock(5), vec![tcp()], &["UDP4: unavailable"], false, 1), [Some(5000)]);
        assert_eq!(read(&mut tracker, clock(10), vec![closing], &[], false, 1), [None]);
        assert_eq!(read(&mut tracker, clock(15), vec![tcp()], &[], false, 1), [Some(0)]);
        assert!(read(&mut tracker, clock(20), vec![], &[], false, 1).is_empty());
        assert_eq!(read(&mut tracker, clock(25), vec![tcp()], &[], false, 1), [Some(0)]);
    }

    #[test]
    fn resets_on_resume_partial_reads_long_gaps_and_clock_discontinuities() {
        let mut tracker = TcpObservation::default();
        let start = Instant::now();
        let mut sample = |seconds, wall, errors: &[&str], reset| {
            read(&mut tracker, (start + Duration::from_secs(seconds), wall), vec![tcp()], errors, reset, 1)
        };
        assert_eq!(sample(0, 0, &[], false), [Some(0)]);
        assert_eq!(sample(5, 5000, &[], true), [Some(0)]);
        assert_eq!(sample(10, 10000, &["tcp6: unavailable"], false), [None]);
        assert_eq!(sample(15, 15000, &[], false), [Some(0)]);
        assert_eq!(sample(20, 20000, &[], false), [Some(5000)]);
        assert_eq!(sample(50, 50000, &[], false), [Some(0)]);
        assert_eq!(sample(55, 95000, &[], false), [Some(0)]);
        assert_eq!(sample(60, 78000, &[], false), [Some(0)]);
    }

    #[test]
    fn rejects_ambiguous_rows_and_detects_reused_process_or_socket_identity() {
        let mut tracker = TcpObservation::default();
        let start = Instant::now();
        let clock = |sec| (start + Duration::from_secs(sec), sec as i64 * 1000);
        assert_eq!(read(&mut tracker, clock(0), vec![tcp()], &[], false, 1), [Some(0)]);
        assert_eq!(read(&mut tracker, clock(5), vec![tcp(), tcp()], &[], false, 1), [None, None]);
        assert_eq!(read(&mut tracker, clock(10), vec![tcp()], &[], false, 1), [Some(0)]);
        assert_eq!(read(&mut tracker, clock(15), vec![tcp()], &[], false, 2), [Some(0)]);
        let different_inode = || Socket { inode: Some(8), ..tcp() };
        assert_eq!(read(&mut tracker, clock(20), vec![different_inode()], &[], false, 2), [Some(0)]);
        assert_eq!(read(&mut tracker, clock(25), vec![different_inode()], &[], false, 2), [Some(5000)]);
    }
}
