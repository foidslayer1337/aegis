//! Same-user local control of the sampler. There is no TCP or HTTP listener.
pub mod autostart;
mod desktop;
mod engine;
pub use desktop::{ControlStatus, Desktop};
#[cfg(target_os = "linux")]
#[path = "unix.rs"]
mod platform;
#[cfg(windows)]
#[path = "windows.rs"]
mod platform;

pub use engine::{Answer, Engine, Profile, Request, Status};
pub use platform::Endpoint;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;
use std::{
    io::{self, ErrorKind},
    path::Path,
    time::Duration,
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    time::{timeout, timeout_at, Instant},
};

const VERSION: u8 = 1;
const REQUEST_LIMIT: usize = 32 * 1024;
const RESPONSE_LIMIT: usize = 16 * 1024 * 1024;
const IO_TIMEOUT: Duration = Duration::from_secs(2);
const CLIENT_TIMEOUT: Duration = Duration::from_secs(12);

#[derive(Debug)]
pub struct AccessError {
    connection: bool,
    error: io::Error,
}

impl AccessError {
    pub fn absent(&self) -> bool {
        self.connection
            && matches!(
                self.error.kind(),
                ErrorKind::NotFound | ErrorKind::ConnectionRefused
            )
    }

    pub fn may_fall_back(&self) -> bool {
        self.absent() || (self.connection && self.error.kind() == ErrorKind::PermissionDenied)
    }
}

impl std::fmt::Display for AccessError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.error.fmt(out)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    version: u8,
    request: Request,
}

#[derive(Serialize)]
struct Outgoing<'a> {
    version: u8,
    request: &'a Request,
}

async fn read_frame<T: DeserializeOwned>(
    stream: &mut (impl AsyncRead + Unpin),
    limit: usize,
) -> io::Result<T> {
    let len = stream.read_u32().await? as usize;
    if len == 0 || len > limit {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "Invalid core frame length",
        ));
    }
    let mut bytes = vec![0; len];
    stream.read_exact(&mut bytes).await?;
    serde_json::from_slice(&bytes).map_err(|error| io::Error::new(ErrorKind::InvalidData, error))
}

async fn write_frame(
    stream: &mut (impl AsyncWrite + Unpin),
    value: &impl Serialize,
    limit: usize,
) -> io::Result<()> {
    let bytes = serde_json::to_vec(value)?;
    if bytes.len() > limit {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "Core response exceeds the frame limit",
        ));
    }
    stream.write_u32(bytes.len() as u32).await?;
    stream.write_all(&bytes).await
}

pub fn runtime() -> io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
}

pub async fn call(endpoint: &Endpoint, request: &Request) -> Result<Answer<Value>, AccessError> {
    let timed_out = |connection| AccessError {
        connection,
        error: io::Error::new(ErrorKind::TimedOut, "Core request timed out"),
    };
    let stream = timeout(IO_TIMEOUT, endpoint.connect())
        .await
        .map_err(|_| timed_out(true))?
        .map_err(|error| AccessError {
            connection: true,
            error,
        })?;
    timeout(CLIENT_TIMEOUT, transfer(stream, request))
        .await
        .map_err(|_| timed_out(false))?
        .map_err(|error| AccessError {
            connection: false,
            error,
        })
}

async fn transfer(
    mut stream: impl AsyncRead + AsyncWrite + Unpin,
    request: &Request,
) -> io::Result<Answer<Value>> {
    write_frame(
        &mut stream,
        &Outgoing {
            version: VERSION,
            request,
        },
        REQUEST_LIMIT,
    )
    .await?;
    let value = read_frame(&mut stream, RESPONSE_LIMIT).await?;
    // Let the client read the reply before disconnecting a Windows pipe.
    let _ = stream.write_u8(1).await;
    Ok(value)
}

async fn exchange(
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
    engine: &mut Engine,
    status: Status,
) -> bool {
    let Ok(Ok(envelope)) = timeout(IO_TIMEOUT, read_frame::<Envelope>(stream, REQUEST_LIMIT)).await
    else {
        return false;
    };
    let accepted = envelope.version == VERSION;
    let stop = accepted && matches!(envelope.request, Request::Stop);
    let answer = match (accepted, stop) {
        (false, _) => Err("Background sampler protocol version mismatch".into()),
        (_, true) => Ok(Value::Null),
        (_, false) => engine.handle(envelope.request, status),
    };
    if matches!(
        timeout(IO_TIMEOUT, write_frame(stream, &answer, RESPONSE_LIMIT)).await,
        Ok(Ok(()))
    ) {
        let _ = timeout(IO_TIMEOUT, stream.read_u8()).await;
    }
    stop
}

pub fn run(dir: &Path, profile: Profile) -> Answer<()> {
    let cadence = profile.cadence()?;
    let status = Status {
        background: true,
        cadence: Some(cadence),
        eco: profile.eco,
    };
    let mut engine = Engine::open(dir)?;
    engine.check_ready()?;
    let dir = dir.canonicalize().map_err(|error| error.to_string())?;
    let endpoint = Endpoint::new(&dir).map_err(|error| error.to_string())?;
    runtime()
        .map_err(|error| error.to_string())?
        .block_on(async {
            // Declare the listener inside the runtime so its endpoint is removed before the engine unlocks.
            let mut server = endpoint.bind().map_err(|error| error.to_string())?;
            let delay = Duration::from_secs(cadence);
            let mut next = Instant::now();
            loop {
                if Instant::now() >= next {
                    engine.background_sample(status);
                    next = Instant::now() + delay;
                }
                let stop = match timeout_at(next, server.accept()).await {
                    Err(_) => continue,
                    Ok(Err(error)) if error.kind() == ErrorKind::PermissionDenied => continue,
                    Ok(Err(error)) => return Err(error.to_string()),
                    Ok(Ok(mut stream)) => exchange(&mut stream, &mut engine, status).await,
                };
                server.finish();
                if stop {
                    return Ok(());
                }
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_and_oversized_ipc_frames_are_rejected() {
        runtime().unwrap().block_on(async {
            let (mut client, mut server) = tokio::io::duplex(128);
            client.write_u32(REQUEST_LIMIT as u32 + 1).await.unwrap();
            let error = read_frame::<Envelope>(&mut server, REQUEST_LIMIT)
                .await
                .err()
                .unwrap();
            assert_eq!(error.kind(), ErrorKind::InvalidData);

            let invalid = br#"{"version":1,"request":"status","extra":true}"#;
            client.write_u32(invalid.len() as u32).await.unwrap();
            client.write_all(invalid).await.unwrap();
            let error = read_frame::<Envelope>(&mut server, REQUEST_LIMIT)
                .await
                .err()
                .unwrap();
            assert_eq!(error.kind(), ErrorKind::InvalidData);

            write_frame(
                &mut client,
                &Outgoing {
                    version: VERSION,
                    request: &Request::Status,
                },
                REQUEST_LIMIT,
            )
            .await
            .unwrap();
            let good = read_frame::<Envelope>(&mut server, REQUEST_LIMIT)
                .await
                .unwrap();
            assert_eq!(good.version, VERSION);
            assert!(matches!(good.request, Request::Status));
        });
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn connected_unix_streams_round_trip_core_commands() {
        let dir = std::env::temp_dir().join(format!(
            "aegis-ipc-{}-{}",
            std::process::id(),
            crate::epoch()
        ));
        {
            let mut engine = Engine::open(&dir).unwrap();
            let status = Status {
                background: true,
                cadence: Some(2),
                eco: false,
            };
            runtime().unwrap().block_on(async {
                for (request, expected, stop) in [
                    (
                        Request::Status,
                        serde_json::to_value(status).unwrap(),
                        false,
                    ),
                    (Request::Configure(1), Value::Null, false),
                    (Request::Stop, Value::Null, true),
                ] {
                    let (client, mut server) = tokio::net::UnixStream::pair().unwrap();
                    let reply = tokio::spawn(async move { transfer(client, &request).await });
                    assert_eq!(exchange(&mut server, &mut engine, status).await, stop);
                    assert_eq!(reply.await.unwrap().unwrap().unwrap(), expected);
                }
            });
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_lost_response_never_allows_foreground_replay() {
        let failed_open = AccessError {
            connection: true,
            error: ErrorKind::NotFound.into(),
        };
        let response_lost = AccessError {
            connection: false,
            error: ErrorKind::NotFound.into(),
        };
        assert!(failed_open.may_fall_back());
        assert!(!response_lost.may_fall_back());
    }
}
