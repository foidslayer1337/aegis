//! User-owned OS registration for the optional background monitor.
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as platform;
#[cfg(windows)]
pub use windows::supervise;

use super::{engine, Answer, Profile};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, ErrorKind, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const ENABLED: &str = "core-login.json";
const REMOVING: &str = "core-login-removing.json";
const MANAGED_ARGUMENT: &str = "--aegis-managed-core";

#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Login {
    Off,
    Enabled,
    Removing,
}

pub(super) fn state(directory: &Path) -> Answer<Login> {
    match (
        directory.join(ENABLED).try_exists().map_err(message)?,
        directory.join(REMOVING).try_exists().map_err(message)?,
    ) {
        (false, false) => Ok(Login::Off),
        (true, false) => Ok(Login::Enabled),
        (false, true) => Ok(Login::Removing),
        (true, true) => Err("Background login settings are inconsistent".into()),
    }
}

pub(super) fn lock(directory: &Path) -> Answer<File> {
    engine::profile_lock(directory, "core-login.lock")
        .map_err(|error| format!("Could not lock Core login settings: {error}"))
}

pub(super) fn enable(directory: &Path, profile: Profile) -> Answer<()> {
    profile.cadence()?;
    let registration = platform::Registration::new(directory)?;
    let executable = platform::launch_path()?;
    let bytes = serde_json::to_vec(&profile).map_err(message)?;
    let path = directory.join(ENABLED);
    let mut file = engine::private_file()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(message)?;
    let written = file.write_all(&bytes).and_then(|_| file.sync_all());
    drop(file);
    if let Err(error) = written {
        return Err(with_cleanup(
            message(error),
            fs::remove_file(path).map_err(message),
        ));
    }
    registration.install(&executable, directory)
}

pub(super) fn begin_removal(directory: &Path) -> Answer<Login> {
    let login = state(directory)?;
    if login == Login::Enabled {
        fs::rename(directory.join(ENABLED), directory.join(REMOVING)).map_err(message)?;
    }
    Ok(login)
}

pub(super) fn finish_removal(directory: &Path) -> Answer<()> {
    platform::Registration::new(directory)?.uninstall()
}

pub(super) fn clear_removal(directory: &Path) -> Answer<()> {
    fs::remove_file(directory.join(REMOVING)).map_err(message)
}

pub(super) fn resume(directory: &Path) -> Answer<()> {
    if state(directory)? != Login::Enabled {
        return Err("Core login startup is not enabled".into());
    }
    platform::Registration::new(directory)?.start()
}

#[cfg(any(windows, test))]
fn supervise_children(
    directory: &Path,
    retry_delay: Duration,
    stable_after: Duration,
    mut run_child: impl FnMut() -> Answer<()>,
) -> Answer<()> {
    let mut retries = 0;
    while state(directory)? == Login::Enabled {
        let started = Instant::now();
        run_child()?;
        if state(directory)? != Login::Enabled {
            break;
        }
        if started.elapsed() >= stable_after {
            retries = 0;
        }
        if retries == 3 {
            // End the scheduled task after its retry budget is spent.
            break;
        }
        retries += 1;
        thread::sleep(retry_delay);
    }
    Ok(())
}

pub fn run(directory: &Path) -> Answer<()> {
    let mut config = match engine::private_file()
        .read(true)
        .open(directory.join(ENABLED))
    {
        Ok(file) => file.take(513),
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(message(error)),
    };
    let mut bytes = Vec::new();
    config.read_to_end(&mut bytes).map_err(message)?;
    if bytes.len() > 512 {
        return Err("Invalid Core login profile".into());
    }
    let profile = serde_json::from_slice::<Profile>(&bytes).map_err(message)?;
    super::run(directory, profile)
}

fn name(directory: &Path) -> String {
    #[cfg(target_os = "linux")]
    use std::os::unix::ffi::OsStrExt;
    #[cfg(windows)]
    use std::os::windows::ffi::OsStrExt;

    #[cfg(target_os = "linux")]
    let bytes = directory.as_os_str().as_bytes().iter().copied();
    #[cfg(windows)]
    let bytes = directory
        .as_os_str()
        .encode_wide()
        .flat_map(u16::to_le_bytes);

    // FNV-1a gives the registration a stable profile name across Rust upgrades.
    let key = bytes.fold(0xcbf29ce484222325u64, |key, byte| {
        (key ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    });
    format!("aegis-core-v1-{key:016x}")
}

fn executable(path: PathBuf) -> Answer<PathBuf> {
    if path.is_absolute() && path.is_file() {
        Ok(path)
    } else {
        Err("Core login startup requires a stable executable path".into())
    }
}

fn message(error: impl ToString) -> String {
    error.to_string()
}

pub(super) fn with_cleanup(error: String, cleanup: Answer<()>) -> String {
    match cleanup {
        Ok(()) => error,
        Err(cleanup) => format!("{error}. Core login cleanup failed: {cleanup}"),
    }
}

fn run_command(command: &mut Command, operation: &str, seconds: u64) -> Answer<()> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = command
        .spawn()
        .map_err(|error| format!("{operation}: {error}"))?;
    let deadline = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < deadline {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => return Err(format!("{operation} failed ({status})")),
            Ok(None) => thread::sleep(Duration::from_millis(50)),
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{operation}: {error}"));
            }
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    Err(format!("{operation} timed out"))
}

fn current_executable() -> Answer<PathBuf> {
    executable(std::env::current_exe().map_err(message)?)
}

fn remove_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        core::{Engine, Request, Status},
        epoch,
    };
    use std::{
        process::Child,
        sync::atomic::{AtomicUsize, Ordering},
    };

    struct TestProfile(PathBuf);

    impl TestProfile {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let dir = std::env::temp_dir().join(format!(
                "aegis-vm-{}-{}-{}",
                std::process::id(),
                epoch(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&dir).unwrap();
            fs::write(dir.join(ENABLED), br#"{"interval":2,"eco":false}"#).unwrap();
            Self(dir)
        }
    }

    impl Drop for TestProfile {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    struct ChildGuard(Child);

    impl Drop for ChildGuard {
        fn drop(&mut self) {
            if self.0.try_wait().ok().flatten().is_none() {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
    }

    fn child(directory: &Path, role: &str) -> ChildGuard {
        ChildGuard(
            Command::new(std::env::current_exe().unwrap())
                .args([
                    "--ignored",
                    "--exact",
                    "core::autostart::tests::supervision_child",
                ])
                .env("AEGIS_TEST_SUPERVISION_DIR", directory)
                .env("AEGIS_TEST_SUPERVISION_ROLE", role)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .spawn()
                .unwrap(),
        )
    }

    #[test]
    #[ignore = "spawned by the supervision tests"]
    fn supervision_child() {
        let directory = PathBuf::from(std::env::var_os("AEGIS_TEST_SUPERVISION_DIR").unwrap());
        let role = std::env::var("AEGIS_TEST_SUPERVISION_ROLE").unwrap();
        if role == "failure" {
            std::process::exit(17);
        }
        let status = Status {
            background: true,
            cadence: Some(2),
            eco: false,
        };
        let mut engine = Engine::open(&directory).unwrap();
        if role == "record" {
            let start = epoch();
            engine.handle(Request::Configure(1), status).unwrap();
            engine.background_sample(status);
            thread::sleep(Duration::from_millis(330));
            engine.background_sample(status);
            let rows = engine
                .handle(Request::History(start, epoch() + 1), status)
                .unwrap();
            assert!(!rows.as_array().unwrap().is_empty());
            let marker = directory.join("recorded.tmp");
            fs::write(&marker, start.to_string()).unwrap();
            fs::rename(marker, directory.join("recorded")).unwrap();
            // The parent forcibly ends the real child after its SQLite commit.
            thread::sleep(Duration::from_secs(30));
            panic!("test child was not stopped");
        }

        let start = fs::read_to_string(directory.join("recorded"))
            .unwrap()
            .parse()
            .unwrap();
        let rows = engine
            .handle(Request::History(start, epoch() + 1), status)
            .unwrap();
        assert!(!rows.as_array().unwrap().is_empty());
        engine.background_sample(status);
        assert_eq!(
            engine.handle(Request::Read(false, false), status).unwrap()["retention"],
            1
        );
    }

    #[test]
    fn supervision_restarts_a_killed_process_and_keeps_its_history() {
        let dir = TestProfile::new();
        let mut launches = 0;
        supervise_children(&dir.0, Duration::ZERO, Duration::from_secs(180), || {
            launches += 1;
            if launches == 1 {
                let mut worker = child(&dir.0, "record");
                let end = Instant::now() + Duration::from_secs(10);
                while !dir.0.join("recorded").exists() {
                    assert!(worker.0.try_wait().unwrap().is_none());
                    assert!(
                        Instant::now() < end,
                        "child did not finish its first SQLite write"
                    );
                    thread::sleep(Duration::from_millis(20));
                }
                worker.0.kill().unwrap();
                assert!(!worker.0.wait().unwrap().success());
            } else {
                assert_eq!(launches, 2);
                assert!(child(&dir.0, "read").0.wait().unwrap().success());
                assert!(begin_removal(&dir.0)? == Login::Enabled);
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(launches, 2);
        assert!(dir.0.join("metrics.sqlite3").is_file());
        assert!(state(&dir.0).unwrap() == Login::Removing);
        clear_removal(&dir.0).unwrap();
        assert!(state(&dir.0).unwrap() == Login::Off);
        assert!(dir.0.join("metrics.sqlite3").is_file());
    }

    #[test]
    fn supervision_limits_crash_loops_and_a_removed_profile_cannot_resume() {
        let dir = TestProfile::new();
        let mut launches = 0;
        supervise_children(&dir.0, Duration::ZERO, Duration::from_secs(180), || {
            launches += 1;
            assert_eq!(child(&dir.0, "failure").0.wait().unwrap().code(), Some(17));
            Ok(())
        })
        .unwrap();
        assert_eq!(launches, 4);
        begin_removal(&dir.0).unwrap();
        supervise_children(&dir.0, Duration::ZERO, Duration::from_secs(180), || {
            panic!("removed profile cannot restart the sampler")
        })
        .unwrap();
        assert!(resume(&dir.0).is_err());
    }
}
