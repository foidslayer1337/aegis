use super::{
    current_executable, executable, message, name, remove_file, run_command, MANAGED_ARGUMENT,
};
use crate::core::{engine, Answer};
use std::{
    env, fs,
    io::{ErrorKind, Write},
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::Command,
};

const HEADER: &str = "# AEGIS managed Core login unit v1\n";

pub(super) struct Registration {
    folder: PathBuf,
    unit: String,
}

pub(super) fn launch_path() -> Answer<PathBuf> {
    // The executable inside a mounted AppImage disappears when its launcher exits.
    if let Some(image) = env::var_os("APPIMAGE") {
        return executable(image.into());
    }
    current_executable()
}

fn argument(path: &Path) -> String {
    // systemd uses C-style quoting, specifier expansion and, unless disabled,
    // shell-like environment substitution. The unit disables the latter with ':'.
    let mut argument = String::from("\"");
    for &byte in path.as_os_str().as_bytes() {
        match byte {
            b'%' => argument.push_str("%%"),
            b'"' => argument.push_str("\\\""),
            b'\\' => argument.push_str("\\\\"),
            32..=126 => argument.push(char::from(byte)),
            _ => {
                use std::fmt::Write as _;
                let _ = write!(argument, "\\x{byte:02x}");
            }
        }
    }
    argument.push('"');
    argument
}

fn unit_contents(executable: &Path, directory: &Path) -> String {
    format!(
        "{HEADER}[Unit]\nDescription=AEGIS Core background monitor\nStartLimitIntervalSec=3min\nStartLimitBurst=5\n\n[Service]\nType=exec\nExecStart=:{} {MANAGED_ARGUMENT} {}\nRestart=on-failure\nRestartSec=5s\nTimeoutStopSec=5s\n\n[Install]\nWantedBy=default.target\n",
        argument(executable),
        argument(directory)
    )
}

impl Registration {
    pub(super) fn new(directory: &Path) -> Answer<Self> {
        // SAFETY: geteuid reads process metadata and takes no pointers.
        if unsafe { libc::geteuid() } == 0 {
            return Err("Core login startup requires a regular user session".into());
        }
        let config = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| {
                env::var_os("HOME")
                    .map(PathBuf::from)
                    .filter(|path| path.is_absolute())
                    .map(|path| path.join(".config"))
            })
            .ok_or("Could not locate the user systemd configuration")?;
        Ok(Self {
            folder: config.join("systemd").join("user"),
            unit: format!("{}.service", name(directory)),
        })
    }

    fn systemctl(&self, arguments: &[&str], operation: &str) -> Answer<()> {
        run_command(
            Command::new("/usr/bin/systemctl")
                .args(["--user", "--no-ask-password"])
                .args(arguments),
            operation,
            8,
        )
    }

    fn write_unit(
        &self,
        executable: &Path,
        directory: &Path,
        reload: impl FnOnce() -> Answer<()>,
    ) -> Answer<()> {
        fs::create_dir_all(&self.folder).map_err(message)?;
        let unit = self.folder.join(&self.unit);
        let mut file = engine::private_file()
            .write(true)
            .create_new(true)
            .open(&unit)
            .map_err(|error| format!("Could not create the Core systemd unit: {error}"))?;
        let written = file
            .write_all(unit_contents(executable, directory).as_bytes())
            .and_then(|_| file.sync_all());
        drop(file);
        if let Err(error) = written {
            return Err(super::with_cleanup(
                message(error),
                remove_file(&unit).map_err(message),
            ));
        }
        reload().map_err(|error| super::with_cleanup(error, remove_file(&unit).map_err(message)))
    }

    pub(super) fn install(&self, executable: &Path, directory: &Path) -> Answer<()> {
        self.write_unit(executable, directory, || {
            self.systemctl(&["daemon-reload"], "Reload user systemd units")
        })?;
        self.systemctl(
            &["enable", "--now", &self.unit],
            "Enable and start the Core unit",
        )
    }

    pub(super) fn uninstall(&self) -> Answer<()> {
        let path = self.folder.join(&self.unit);
        match fs::symlink_metadata(&path) {
            Ok(meta) => {
                Self::validate_unit(&path, meta)?;
                self.systemctl(
                    &["disable", "--now", &self.unit],
                    "Disable and stop the Core unit",
                )?;
                remove_file(&path).map_err(message)?;
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                let link = self.folder.join("default.target.wants").join(&self.unit);
                match fs::read_link(&link) {
                    Ok(target) if target == path => remove_file(&link).map_err(message)?,
                    Ok(_) => return Err("Core startup link is no longer owned by AEGIS".into()),
                    Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
                    Err(error) => return Err(message(error)),
                }
            }
            Err(error) => return Err(message(error)),
        }
        self.systemctl(
            &["daemon-reload"],
            "Reload user systemd units after Core removal",
        )
    }

    fn validate_unit(path: &Path, metadata: fs::Metadata) -> Answer<()> {
        if !metadata.is_file()
            || metadata.len() > 16_384
            || !fs::read_to_string(path)
                .map_err(message)?
                .starts_with(HEADER)
        {
            return Err("Core unit is no longer owned by AEGIS".into());
        }
        Ok(())
    }

    pub(super) fn start(&self) -> Answer<()> {
        let path = self.folder.join(&self.unit);
        Self::validate_unit(&path, fs::symlink_metadata(&path).map_err(message)?)?;
        if self
            .systemctl(
                &["is-failed", "--quiet", &self.unit],
                "Read Core unit state",
            )
            .is_ok()
        {
            self.systemctl(
                &["reset-failed", &self.unit],
                "Reset Core unit failure state",
            )?;
        }
        self.systemctl(&["start", &self.unit], "Resume the Core unit")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

    #[test]
    fn unit_preserves_paths_with_spaces_and_systemd_syntax() {
        let bin = Path::new(OsStr::from_bytes(
            b"/opt/AEGIS \"test\" \\ %n $X/g\xc3\xb3ra",
        ));
        let profile = Path::new("/home/test/.local/share/aegis");
        let body = unit_contents(bin, profile);
        assert!(body.contains(r#"ExecStart=:"/opt/AEGIS \"test\" \\ %%n $X/g\xc3\xb3ra" --aegis-managed-core "/home/test/.local/share/aegis""#));
        assert!(body.contains("Restart=on-failure"));
        assert!(body.contains("WantedBy=default.target"));
    }

    #[test]
    fn failed_reload_only_removes_the_unit_just_created() {
        let folder = std::env::temp_dir().join(format!(
            "aegis-unit-{}-{}",
            std::process::id(),
            crate::epoch()
        ));
        fs::create_dir(&folder).unwrap();
        let registration = Registration {
            folder: folder.clone(),
            unit: "aegis-test.service".into(),
        };
        let other = folder.join("other.service");
        fs::write(&other, "another service").unwrap();
        let result = registration.write_unit(Path::new("/usr/bin/true"), &folder, || {
            run_command(&mut Command::new("/usr/bin/false"), "Test unit reload", 2)
        });
        assert!(result.unwrap_err().contains("Test unit reload"));
        assert!(!folder.join(&registration.unit).exists());
        assert_eq!(fs::read_to_string(other).unwrap(), "another service");
        fs::remove_dir_all(folder).unwrap();
    }
}
