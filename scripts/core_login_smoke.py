"""Exercise the actual scheduler and AEGIS binary on disposable CI runners."""
import os
from pathlib import Path
import subprocess
import tempfile
import time

import psutil

WINDOWS = os.name == "nt"
EXE = Path("src-tauri/target/release", "aegis.exe" if WINDOWS else "aegis").resolve()


def control(*args):
    subprocess.run([str(EXE), *map(str, args)], check=True, timeout=100)


def sampler(profile, exclude=None, command="--aegis-managed-core"):
    for proc in psutil.process_iter(["cmdline"]):
        try:
            args = proc.info["cmdline"] or []
            if (
                len(args) == 3
                and args[1] == command
                and proc.pid != exclude
                and os.path.samefile(args[2], profile)
            ):
                return proc
        except (OSError, psutil.Error):
            continue
    return None


def wait_for(predicate, seconds, failure):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        value = predicate()
        if value:
            return value
        time.sleep(0.25)
    raise RuntimeError(failure)


def windows_task(profile):
    script = r"""
$ErrorActionPreference = 'Stop'
foreach ($task in (Get-ScheduledTask -TaskPath '\' -TaskName 'aegis-core-v1-*' -ErrorAction SilentlyContinue)) {
    if ($task.Description -cne 'AEGIS managed Core login task v1') { continue }
    foreach ($action in $task.Actions) {
        if ($action.Arguments -and $action.Arguments.Contains($env:AEGIS_TEST_PROFILE)) {
            if ($task.Principal.RunLevel -ne 'Limited' -or
                $task.Principal.LogonType -ne 'Interactive' -or
                $task.Settings.RestartCount -ne 3 -or
                $task.Settings.RestartInterval -ne 'PT1M' -or
                $task.Settings.ExecutionTimeLimit -ne 'PT0S' -or
                $task.Triggers.CimClass.CimClassName -ne 'MSFT_TaskLogonTrigger' -or
                -not $action.Arguments.StartsWith('--aegis-supervise-core ')) {
                throw 'Unexpected Core task definition'
            }
            Write-Output $task.TaskName
        }
    }
}
"""
    result = subprocess.run(
        ["powershell.exe", "-NoProfile", "-NonInteractive", "-Command", script],
        check=True, text=True, capture_output=True, timeout=25,
        env={**os.environ, "AEGIS_TEST_PROFILE": str(profile)},
    )
    return result.stdout.strip()


def linux_units():
    home = Path(os.environ.get("XDG_CONFIG_HOME", Path.home() / ".config"))
    return set((home / "systemd" / "user").glob("aegis-core-v1-*.service"))


def exercise(profile):
    existing = None if WINDOWS else linux_units()
    registration = None
    try:
        # Keep the persisted AEGIS settings in an isolated profile.
        control("--aegis-login-on", profile, 2, "standard")
        first = wait_for(lambda: sampler(profile), 15, "Core failed to start under OS supervision")
        if WINDOWS:
            registration = windows_task(profile)
            assert registration.startswith("aegis-core-v1-"), registration
            launcher = sampler(profile, command="--aegis-supervise-core")
            assert launcher and launcher.pid == first.ppid(), "Core was not started by the scheduled launcher"
        else:
            registered = linux_units() - existing
            assert len(registered) == 1, registered
            registration = registered.pop()
            subprocess.run(
                ["systemctl", "--user", "is-enabled", registration.name], check=True, timeout=10,
            )
        assert (profile / "core-login.json").is_file()
        assert (profile / "metrics.sqlite3").is_file()
        first.kill()
        first.wait(timeout=12)
        second = wait_for(lambda: sampler(profile, first.pid), 115, "OS did not restart Core")
        time.sleep(2)
        assert second.is_running(), "The recovered Core exited during startup"
        print(f"CORE LOGIN: observed restart {first.pid} -> {second.pid}", flush=True)
        control("--aegis-login-off", profile)
        control("--aegis-login-off", profile)
        assert not sampler(profile), "Core is still running after removal"
        assert not (profile / "core-login.json").exists()
        assert not (profile / "core-login-removing.json").exists()
        assert (profile / "metrics.sqlite3").is_file(), "Removing autostart removed the database"
        if WINDOWS:
            assert not windows_task(profile), f"Scheduled task {registration} survived removal"
            assert not sampler(profile, command="--aegis-supervise-core"), "The scheduled launcher survived removal"
        else:
            assert not registration.exists(), f"Unit {registration} survived removal"
            assert not (registration.parent / "default.target.wants" / registration.name).is_symlink()
        print("CORE LOGIN: startup, restart, removal, and retained SQLite verified", flush=True)
    finally:
        if (profile / "core-login.json").exists() or (profile / "core-login-removing.json").exists():
            control("--aegis-login-off", profile)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="AEGIS login % test ") as folder:
        exercise(Path(folder).resolve())
