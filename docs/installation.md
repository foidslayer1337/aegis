# Install and build AEGIS

## Download

Open [Releases](https://github.com/foidslayer1337/aegis/releases) while signed in to an account with repository access. Use assets from the same release as the checksum list. The source archives do not include an executable. A failed or pending build does not produce a new release.

| Platform | Asset | How to start |
| --- | --- | --- |
| Windows x64 | `AEGIS-0.15.0-windows-x64-setup.exe` | Run the per-user NSIS installer and open AEGIS. |
| Windows x64 | `AEGIS-0.15.0-windows-x64-portable.exe` | Run the standalone executable. Settings and SQLite still use the local profile. |
| Fedora x86_64 | `AEGIS-0.15.0-linux-x86_64.rpm` | Open with the software installer or use DNF. |
| Other compatible x86_64 Linux | `AEGIS-0.15.0-linux-x86_64.AppImage` | Make the file executable and run it as your usual user. |

This preview has no trusted publisher signature. Keep operating system protections enabled. SHA-256 can detect a changed download. A checksum distributed alongside a file cannot independently authenticate the publisher.

Close any running copy before upgrading. Keep the existing application profile if you want to retain preferences and optional history. The application ID is unchanged. Version 0.5 adds tables for observed volumes and optional details. Upgrades preserve existing aggregate history. Close AEGIS and back up your profile before downgrading. Older versions do not prune the new tables. The portable Windows binary also writes user settings to disk.

Before replacing or rolling back AEGIS, stop the background process in Settings.

Add `--eco` when launching the executable or AppImage for a temporary Eco session. Existing preferences are preserved. Desktop notifications are disabled by default. You can try the manual test in **Settings** after enabling notifications. Linux requires a desktop session with the freedesktop notification service. A successful submission is not proof of on-screen display.

### Windows 11

The desktop needs Microsoft Edge WebView2 Runtime. It normally ships with Windows 11. The installer may download a missing runtime. For the portable build, use the [Microsoft runtime installer](https://developer.microsoft.com/microsoft-edge/webview2/) if required.

From a PowerShell window in the download folder, compute the hash and compare the selected filename's entry in `SHA256SUMS.txt`.

```powershell
Get-FileHash -Algorithm SHA256 .\AEGIS-0.15.0-windows-x64-portable.exe
```

Use the setup filename instead when installing. Remove the installed application from Settings → Apps. The portable binary can be removed after closing it.

The optional DNS and protection panels use system Windows PowerShell with built-in modules. If a local policy blocks a command, the app leaves that reading unavailable. No additional privileges are needed to open AEGIS. Use the tray icon's menu to hide or reopen the window.

### Fedora KDE and other Linux desktops

For full passive neighbor and route data, AEGIS reads the system's iproute2 utility from fixed paths. Without it, the Linux fallback reads completed IPv4 entries from `/proc/net/arp` when available. Diagnostics will mark missing routes as unavailable.

In the download directory with the matching checksum file, check the selected file. Continue only when the check succeeds.

```sh
grep -F '  AEGIS-0.15.0-linux-x86_64.rpm' SHA256SUMS.txt | sha256sum --check
sudo dnf install ./AEGIS-0.15.0-linux-x86_64.rpm
```

DNF requires administrator approval for installation. Launch AEGIS as a normal user. To use the AppImage instead, check it and mark it executable.

```sh
grep -F '  AEGIS-0.15.0-linux-x86_64.AppImage' SHA256SUMS.txt | sha256sum --check
chmod u+x AEGIS-0.15.0-linux-x86_64.AppImage
./AEGIS-0.15.0-linux-x86_64.AppImage
```

Tray support depends on the desktop and AppIndicator support. The menu minimizes the window on Linux. DNS configuration comes from the system resolver files.

AppImage support can depend on the host's FUSE setup. If the image cannot mount, use the RPM on Fedora or build from source. Linux CI uses Ubuntu and a virtual X display. Native KDE Wayland, driver-specific rendering, and distribution upgrades require separate validation.

## Build from a checkout

1. Install Git, Node.js 24 with npm, and current stable Rust using [rustup](https://rustup.rs/). Use the MSVC Rust toolchain on Windows.
2. Follow [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your system. Windows builds require Microsoft C++ Build Tools, a Windows SDK and WebView2. Fedora needs WebKitGTK 4.1 development files, C/C++ tools, librsvg and the packages listed in the Fedora section. Packaging tools may fetch platform-specific dependencies.
3. Clone the private repository using your normal GitHub authentication. Run the following in a terminal.

```sh
git clone https://github.com/foidslayer1337/aegis.git
cd aegis
npm ci
python scripts/country_db.py
python scripts/asn_db.py
npm run icons
npm test
npm run build
cargo test --release --locked --manifest-path src-tauri/Cargo.toml --lib
```

Start the desktop with `npm run tauri -- dev`. Running Vite alone gives no native IPC bridge. The UI shows the missing data source instead of inventing statistics.

Build installers on their target OS.

```powershell
npm run tauri -- build --bundles nsis
```

```sh
npm run tauri -- build --bundles rpm,appimage
```

Find the release executable in `src-tauri/target/release/` and packages in its `bundle/` directory. Generated icons come from the versioned SVG. Keep the Cargo and npm lock files under source control.

Before compiling 0.6 or later, run `python scripts/country_db.py` from the project root. It converts the published DB-IP Lite CSV and verifies the upstream SHA-256. The generated index is excluded from Git. A local copy of the matching CSV can be supplied as an argument. Version 0.6 retrieves the upstream checksum during the build. Runtime builds do not need an internet connection to resolve countries.

Run `python scripts/asn_db.py` after installing the locked npm dependencies in source builds with IP Intelligence. It converts the bundled IPv4 and IPv6 CSVs from the pinned IPtoASN package to `src-tauri/asn.bin` without fetching another file. Re-run it when changing the pinned dataset.

### Optional Ollama setup

Start an existing Ollama installation with [cloud features disabled](https://docs.ollama.com/faq#how-do-i-disable-ollamas-cloud-features). Install a local GGUF model separately. In AEGIS, open **Analityk**, list local models, select a topic and review the preview before sending. The desktop continues to work when Ollama is unavailable. The bundled report and audit features do not require a model.

For an offline source build with a previously verified data file, run `python scripts/country_db.py path-to-dbip-country.csv --sha256 <recorded-digest>` before Cargo.

Version 0.9 adds an archive table. On downgrade, older builds will leave that table unused. To remove the archive before downgrading, use **Zdarzenia / Events → Archiwum / Archive → Wyłącz i usuń archiwum / Turn off and delete archive**.
