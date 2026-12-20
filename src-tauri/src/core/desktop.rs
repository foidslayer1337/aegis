use super::{self as core, Answer, Endpoint, Engine, Profile, Request, Status};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{
    io,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, SyncSender},
    time::{Duration, Instant},
};

enum Job {
    Request(Request),
    Start(Profile),
    Stop,
}

pub struct Desktop(SyncSender<(Job, Instant, SyncSender<Answer<Value>>)>);

struct Supervisor {
    directory: PathBuf,
    endpoint: Endpoint,
    runtime: tokio::runtime::Runtime,
    local: Option<Engine>,
    child: Option<Child>,
}

fn text(error: impl ToString) -> String {
    error.to_string()
}

impl Supervisor {
    fn new(path: &Path) -> Answer<Self> {
        std::fs::create_dir_all(path).map_err(text)?;
        let directory = path.canonicalize().map_err(text)?;
        let endpoint = Endpoint::new(&directory).map_err(text)?;
        Ok(Self {
            directory,
            endpoint,
            runtime: core::runtime().map_err(text)?,
            local: None,
            child: None,
        })
    }

    fn open_local(&mut self) -> Answer<&mut Engine> {
        if self.local.is_none() {
            self.local = Some(Engine::open(&self.directory)?);
        }
        self.local
            .as_mut()
            .ok_or_else(|| "Desktop sampler unavailable".into())
    }

    fn call(&self, request: &Request) -> Result<Answer<Value>, core::AccessError> {
        self.runtime.block_on(core::call(&self.endpoint, request))
    }

    fn request(&mut self, request: Request) -> Answer<Value> {
        if let Some(engine) = &mut self.local {
            return engine.handle(request, Status::DESKTOP);
        }
        // A missing endpoint allows a local fallback. Once connected, a lost response never
        // replays a possibly committed write on the desktop.
        match self.call(&request) {
            Ok(answer) => answer,
            Err(error) if error.may_fall_back() => {
                self.open_local()?.handle(request, Status::DESKTOP)
            }
            Err(error) => Err(text(error)),
        }
    }

    fn start(&mut self, profile: Profile) -> Answer<Value> {
        profile.cadence()?;
        if self.local.is_none() {
            match self.call(&Request::Status) {
                Ok(status) => return status,
                Err(error) if error.absent() => (),
                Err(error) => return Err(text(error)),
            }
        }
        let mut command = Command::new(std::env::current_exe().map_err(text)?);
        command
            .arg("--aegis-core")
            .arg(&self.directory)
            .arg(profile.interval.to_string())
            .arg(if profile.eco { "eco" } else { "standard" })
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            use windows_sys::Win32::System::Threading::DETACHED_PROCESS;
            command.creation_flags(DETACHED_PROCESS);
        }
        self.local = None;
        if self.child.is_none() {
            self.child = Some(command.spawn().map_err(text)?);
        }
        let started = Instant::now();
        loop {
            match self.call(&Request::Status) {
                Ok(status) => return status,
                Err(error) if error.absent() && started.elapsed() < Duration::from_secs(8) => {
                    if self.reap() {
                        return Err("Background sampler exited during startup".into());
                    }
                    std::thread::sleep(Duration::from_millis(75));
                }
                Err(error) if error.absent() => {
                    return Err("Background sampler is still starting".into())
                }
                Err(error) => return Err(text(error)),
            }
        }
    }

    fn stop(&mut self) -> Answer<Value> {
        if self.local.is_none() {
            match self.call(&Request::Stop) {
                Ok(status) => {
                    status?;
                }
                Err(error) if error.absent() => (),
                Err(error) => return Err(text(error)),
            }
            let start = Instant::now();
            loop {
                match Engine::open(&self.directory) {
                    Ok(engine) => {
                        self.local = Some(engine);
                        break;
                    }
                    Err(_) if start.elapsed() < Duration::from_secs(2) => {
                        std::thread::sleep(Duration::from_millis(50))
                    }
                    Err(error) => return Err(error),
                }
            }
        }
        self.reap();
        serde_json::to_value(Status::DESKTOP).map_err(text)
    }

    fn reap(&mut self) -> bool {
        if self
            .child
            .as_mut()
            .is_some_and(|child| matches!(child.try_wait(), Ok(Some(_))))
        {
            self.child = None;
            return true;
        }
        false
    }
}

impl Desktop {
    pub fn spawn(directory: Answer<PathBuf>) -> io::Result<Self> {
        let (sender, queue) = mpsc::sync_channel::<(Job, Instant, SyncSender<Answer<Value>>)>(4);
        std::thread::Builder::new()
            .name("aegis-desktop-sampler".into())
            .spawn(move || {
                // Create the collector and PDH handles on the same thread that uses and drops them.
                let mut supervisor = directory.and_then(|path| Supervisor::new(&path));
                loop {
                    if let Ok(host) = &mut supervisor {
                        host.reap();
                    }
                    let (job, queued, reply) = match queue.recv_timeout(Duration::from_secs(5)) {
                        Ok(message) => message,
                        Err(mpsc::RecvTimeoutError::Timeout) => continue,
                        Err(mpsc::RecvTimeoutError::Disconnected) => return,
                    };
                    if queued.elapsed() >= Duration::from_secs(15) {
                        let _ = reply.send(Err("Sampler queue timed out".into()));
                        continue;
                    }
                    let result = supervisor.as_mut().map_err(|error| error.clone()).and_then(
                        |host| match job {
                            Job::Request(request) => host.request(request),
                            Job::Start(profile) => host.start(profile),
                            Job::Stop => host.stop(),
                        },
                    );
                    let _ = reply.send(result);
                }
            })?;
        Ok(Self(sender))
    }

    async fn dispatch<T: DeserializeOwned>(&self, job: Job) -> Answer<T> {
        let (tx, rx) = mpsc::sync_channel(1);
        self.0.try_send((job, Instant::now(), tx)).map_err(text)?;
        let value = tokio::task::spawn_blocking(move || rx.recv_timeout(Duration::from_secs(35)))
            .await
            .map_err(text)?
            .map_err(text)??;
        serde_json::from_value(value).map_err(text)
    }

    pub async fn request<T: DeserializeOwned>(&self, request: Request) -> Answer<T> {
        self.dispatch(Job::Request(request)).await
    }

    pub async fn start(&self, profile: Profile) -> Answer<Status> {
        self.dispatch(Job::Start(profile)).await
    }

    pub async fn stop(&self) -> Answer<Status> {
        self.dispatch(Job::Stop).await
    }
}
