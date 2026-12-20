use super::{
    current_executable, message, name, run_command, state, supervise_children, Login,
    MANAGED_ARGUMENT,
};
use crate::core::{platform::current_sid, Answer};
use std::{
    env, io,
    mem::size_of,
    os::windows::{
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    ptr::null,
    time::Duration,
};
use windows_sys::Win32::System::{
    JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    },
    Threading::CREATE_NO_WINDOW,
};

const DESCRIPTION: &str = "AEGIS managed Core login task v1";
const SUPERVISOR_ARGUMENT: &str = "--aegis-supervise-core";

pub(super) struct Registration {
    name: String,
    powershell: PathBuf,
}

pub(super) fn launch_path() -> Answer<PathBuf> {
    current_executable()
}

fn sampler_job() -> io::Result<OwnedHandle> {
    // SAFETY: null inputs create a non-inheritable, unnamed job for this process.
    let raw = unsafe { CreateJobObjectW(null(), null()) };
    if raw.is_null() {
        return Err(io::Error::last_os_error());
    }
    let job = unsafe { OwnedHandle::from_raw_handle(raw.cast()) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: the live job handle and the layout and size of the limits match the requested class.
    if unsafe {
        SetInformationJobObject(
            raw,
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(job)
}

pub fn supervise(directory: &Path) -> Answer<()> {
    if state(directory)? != Login::Enabled {
        return Ok(());
    }
    let job = sampler_job().map_err(message)?;
    let executable = current_executable()?;
    supervise_children(
        directory,
        Duration::from_secs(5),
        Duration::from_secs(180),
        || {
            let mut child = Command::new(&executable)
                .arg(MANAGED_ARGUMENT)
                .arg(directory)
                .creation_flags(CREATE_NO_WINDOW)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(message)?;
            // SAFETY: both owned handles remain live. Closing the job also stops a stuck child.
            if unsafe {
                AssignProcessToJobObject(job.as_raw_handle().cast(), child.as_raw_handle().cast())
            } == 0
            {
                let error = io::Error::last_os_error();
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "Could not supervise the Windows Core process: {error}"
                ));
            }
            child.wait().map_err(message)?;
            Ok(())
        },
    )
}

impl Registration {
    pub(super) fn new(directory: &Path) -> Answer<Self> {
        let windows = env::var_os("SystemRoot")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .ok_or("Windows system directory unavailable")?;
        Ok(Self {
            name: name(directory),
            powershell: windows.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"),
        })
    }

    fn command(&self, script: &str) -> Command {
        let mut command = Command::new(&self.powershell);
        command
            .creation_flags(CREATE_NO_WINDOW)
            .env("AEGIS_LOGIN_TASK", &self.name)
            .env("AEGIS_LOGIN_DESCRIPTION", DESCRIPTION)
            .args(["-NoProfile", "-NonInteractive", "-Command", script]);
        command
    }

    pub(super) fn install(&self, executable: &Path, directory: &Path) -> Answer<()> {
        let sid = current_sid().map_err(|error| error.to_string())?;
        let mut command = self.command(r#"
$ErrorActionPreference = 'Stop'
$name = $env:AEGIS_LOGIN_TASK
$sid = $env:AEGIS_LOGIN_SID
$account = ([System.Security.Principal.SecurityIdentifier]::new($sid)).Translate([System.Security.Principal.NTAccount]).Value
$arg = $env:AEGIS_LOGIN_ARGUMENT + ' ' + [char]34 + $env:AEGIS_LOGIN_DIRECTORY + [char]34
$action = New-ScheduledTaskAction -Execute $env:AEGIS_LOGIN_EXECUTABLE -Argument $arg
$trigger = New-ScheduledTaskTrigger -AtLogOn -User $account
$principal = New-ScheduledTaskPrincipal -UserId $account -LogonType Interactive -RunLevel Limited
$settings = New-ScheduledTaskSettingsSet -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1) -ExecutionTimeLimit ([TimeSpan]::Zero) -MultipleInstances IgnoreNew -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries
Register-ScheduledTask -TaskPath '\' -TaskName $name -Action $action -Trigger $trigger -Settings $settings -Principal $principal -Description $env:AEGIS_LOGIN_DESCRIPTION | Out-Null
Start-ScheduledTask -TaskPath '\' -TaskName $name
"#);
        command
            .env("AEGIS_LOGIN_SID", sid)
            .env("AEGIS_LOGIN_ARGUMENT", SUPERVISOR_ARGUMENT)
            .env("AEGIS_LOGIN_DIRECTORY", directory)
            .env("AEGIS_LOGIN_EXECUTABLE", executable);
        run_command(&mut command, "Register and start the Windows Core task", 18)
    }

    pub(super) fn uninstall(&self) -> Answer<()> {
        let mut command = self.command(r#"
$ErrorActionPreference = 'Stop'
$name = $env:AEGIS_LOGIN_TASK
$task = Get-ScheduledTask -TaskPath '\' | Where-Object { $_.TaskName -ceq $name }
if ($null -eq $task) { exit 0 }
if ($task.Description -cne $env:AEGIS_LOGIN_DESCRIPTION) { throw 'Core task is no longer owned by AEGIS' }
Disable-ScheduledTask -InputObject $task | Out-Null
if ($task.State -eq 'Running') { Stop-ScheduledTask -InputObject $task }
Unregister-ScheduledTask -InputObject $task -Confirm:$false
"#);
        run_command(&mut command, "Remove the Windows Core task", 18)
    }

    pub(super) fn start(&self) -> Answer<()> {
        let mut command = self.command(r#"
$ErrorActionPreference = 'Stop'
$task = Get-ScheduledTask -TaskPath '\' -TaskName $env:AEGIS_LOGIN_TASK
if ($task.Description -cne $env:AEGIS_LOGIN_DESCRIPTION) { throw 'Core task is no longer owned by AEGIS' }
if ($task.State -ne 'Running') { Start-ScheduledTask -InputObject $task }
"#);
        run_command(&mut command, "Resume the Windows Core task", 18)
    }
}
