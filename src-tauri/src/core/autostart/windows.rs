use super::{current_executable, name, run_command, MANAGED_ARGUMENT};
use crate::core::{platform::current_sid, Answer};
use std::{
    env,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
};
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

const DESCRIPTION: &str = "AEGIS managed Core login task v1";

pub(super) struct Registration {
    name: String,
    powershell: PathBuf,
}

pub(super) fn launch_path() -> Answer<PathBuf> {
    current_executable()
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
            .env("AEGIS_LOGIN_ARGUMENT", MANAGED_ARGUMENT)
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
}
