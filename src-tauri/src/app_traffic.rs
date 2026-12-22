use serde::Serialize;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize)]
struct Bytes {
    rx: u64,
    tx: u64,
}

#[derive(Clone, Debug, Serialize)]
struct Row {
    pid: u32,
    started: u64,
    name: String,
    bytes: Bytes,
    sockets: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct Frame {
    status: &'static str,
    at: i64,
    interval_ms: u64,
    examined: usize,
    comparable: usize,
    unassigned: Option<Bytes>,
    rows: Vec<Row>,
    limited: bool,
    error: Option<String>,
}

impl Frame {
    pub(crate) fn empty(status: &'static str, at: i64) -> Self {
        Self {
            status,
            at,
            interval_ms: 0,
            examined: 0,
            comparable: 0,
            unassigned: None,
            rows: Vec::new(),
            limited: false,
            error: None,
        }
    }
}

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub(crate) use linux::Monitor;
