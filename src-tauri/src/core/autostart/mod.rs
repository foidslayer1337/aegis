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
