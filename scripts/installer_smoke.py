"""Launch distribution files on a disposable GitHub runner."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

BUNDLE = Path("src-tauri/target/release/bundle").resolve()
SMOKE = Path("scripts/desktop_smoke.py").resolve()


def one(pattern):
    found = list(BUNDLE.glob(pattern))
    if len(found) != 1:
        raise RuntimeError(f"Expected one bundle matching {pattern}")
    return found[0]


def smoke(exe, profile, ticks=None):
    command = [sys.executable, str(SMOKE), profile, "--exe", str(exe)]
    if ticks:
        command += ["--ticks", str(ticks)]
    subprocess.run(command, check=True, timeout=465)


def windows(target):
    setup = one("nsis/*.exe")
    invocation = subprocess.list2cmdline([str(setup), "/S"]) + f" /D={target}"
    subprocess.run(invocation, check=True, timeout=140)
    try:
        exe = target / "aegis.exe"
        if not exe.is_file():
            raise RuntimeError("NSIS did not install AEGIS into the expected directory")
        smoke(exe, "eco", 48)
        print("INSTALL: NSIS per-user install and native startup, 48 Eco observations", flush=True)
    finally:
        uninstaller = target / "uninstall.exe"
        if uninstaller.is_file():
            subprocess.run([str(uninstaller), "/S"], check=True, timeout=120)


def linux(target):
    rpm = one("rpm/*.rpm")
    subprocess.run(["rpm","-qp","--queryformat","%{NAME} %{VERSION} %{ARCH}\\n",str(rpm)],check=True,timeout=10)
    payload = target / "rpm.cpio"
    with payload.open("wb") as stream:
        subprocess.run(["rpm2cpio",str(rpm)],stdout=stream,check=True,timeout=45)
    with payload.open("rb") as stream:
        subprocess.run(["cpio","--no-absolute-filenames","--quiet","-idm"],cwd=target,stdin=stream,check=True,timeout=45)
    payload.unlink()
    smoke(target / "usr" / "bin" / "aegis","eco",48)
    print("INSTALL: RPM payload metadata, unpack and native startup, 48 Eco observations", flush=True)
    appimage=one("appimage/*.AppImage")
    folder=target / "appimage"
    folder.mkdir()
    subprocess.run([str(appimage),"--appimage-extract"],cwd=folder,stdout=subprocess.DEVNULL,check=True,timeout=65)
    launcher=folder / "squashfs-root" / "AppRun"
    # Preserve the launcher name so it finds its own bundled libraries.
    smoke(launcher, "default")
    print("INSTALL: AppImage extraction and AppRun startup", flush=True)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="aegis-package-") as name:
        target = Path(name)
        if os.name == "nt":
            windows(target)
        else:
            linux(target)
