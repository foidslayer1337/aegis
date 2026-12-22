<p align="center"><img src="assets/mark.svg" width="82" height="82" alt="AEGIS shield"></p>

# AEGIS

**Know your system. Control your network.**

[![Desktop](https://github.com/foidslayer1337/aegis/actions/workflows/desktop.yml/badge.svg)](https://github.com/foidslayer1337/aegis/actions/workflows/desktop.yml)

A local-first desktop monitor for Windows 11 and Linux. Follow a burst of network traffic, identify applications holding TCP connections, review devices your OS has encountered, and inspect system load without sending your activity to a service.

[Download 0.15.0](https://github.com/foidslayer1337/aegis/releases/tag/v0.15.0) · [Raport po polsku](docs/REPORT-0.15.0.pl.md) · [Install and build](docs/installation.md) · [Architecture](docs/architecture.md) · [Roadmap](MASTER_ROADMAP.md) · [Project status](PROJECT_STATUS.md) · [Changes](CHANGELOG.md)

[Android companion preview](https://github.com/foidslayer1337/aegis/releases/tag/companion-v0.1.0) opens exported activity and audit JSON offline. See [Android verification](docs/companion.md).

## Desktop views

| View | What you can do |
| --- | --- |
| Overview | Follow CPU, memory, available GPU counters and established TCP sessions. Select an application to inspect its sockets. |
| System | Sort processes by CPU, RAM or PID. Review disks, available temperature readings and uptime. Select a process to match its PID in Connections. |
| Live traffic | Inspect download and upload rates per adapter. Hover the chart to read a sample. Export the visible window as CSV. |
| Application traffic | Rank observed TCP traffic by process on Linux, filter by name or PID, and chart RX and TX over the last 1, 5 or 15 minutes. |
| Connections | Filter local TCP and UDP sockets by address, name, PID, protocol or state. View observation time for established TCP. Type `pid:123` to match one PID or `ip:192.0.2.1` for an exact local or remote IP. |
| Devices | Explore the passive neighbor radar, filter by adapter or table evidence and give a device a local alias or trust label. Select an address for matching sockets or export the filtered inventory to JSON. |
| Connection map | Filter observed TCP connections by IP family, country or application. Country lookups use a bundled offline index. |
| IP Intelligence | Look up IPv4 and IPv6 addresses offline. See country, ASN, operator and the matched range in the bundled ASN index. Open matching local sockets directly from the result. |
| Diagnostics | Review adapter addresses and default routes with guidance for configuration issues. Read configured DNS addresses on demand and compare two readings. |
| Protection | Run six read-only platform checks and see the evidence, number of verified settings and review guidance. Compare the last two audits in the current window. |
| Events | Review this session or opt into a local archive with daily filters, hour navigation and CSV. |
| History | Pick a date and hour. Select a timestamp for its stored activity, if enabled. |
| Reports | Review one, seven or thirty local days and export totals to PDF, JSON and CSV. Compare adjacent periods and export both in a single CSV. |
| Analyst | On-demand explanation from an installed Ollama model using a preview of numeric observations. |
| Settings | Switch between Polish and English, choose emerald or blue, configure local notifications, thresholds, the tray menu and reduced motion, select Eco mode, adjust sampling or history retention, and back up preferences. |

The default UI is Polish. Switch to English under **Ustawienia → Język**. Press **Ctrl + K** for global search and commands. Try `ip 1.1.1.1` for offline address inspection or `conn pid:1234` to filter sockets. Use **Space** outside controls or the pause button to pause the display. In window mode this also pauses sampling. Resuming starts a new chart. The first reading establishes a baseline.

## Reading the radar

Select **Urządzenia** to see a page of up to eight devices. Click a node to inspect its IPv4 and IPv6 addresses. The first and last times refer to observations of the OS table. An entry can remain cached after a device is disconnected. Unobserved devices can be missing. Spacing and dashed lines are illustrative. The topology panel groups routes and cached neighbors by adapter. It links a route to a neighbor only when the gateway address and interface have a single match. Physical links are unknown.

The cache refreshes on the first poll at least 15 seconds after the previous read. Use **Diagnostyka** for IP configuration and **Zdarzenia** for the session log. An unknown device or a newly observed listener is a reason to check context. Neither implies an attack. Internet and DNS reachability are untested.

On a partial read, **Cała sesja / All session** shows earlier observations. Linux may fall back to IPv4-only ARP. Use **Eksport JSON / Export JSON** to save all filtered rows to Downloads, including rows on other radar pages. The `aegis.inventory.v1` file includes the source, coverage, sampling state and observation timestamps in Unix milliseconds. It can contain local labels, addresses and trust annotations.

Use **Rejestr MAC / MAC registry** in the device view to load the MA-L, MA-M and MA-S CSV files for offline prefix matches during this session. Details show the block registrant and matching prefix length. Download the files from the [IEEE Registration Authority](https://standards.ieee.org/products-programs/regauth/).

Open **Urządzenia → Archiwum urządzeń** and choose 1, 7 or 30 days to keep observations across app restarts. The archive is off by default. It records the adapter, MAC and observation times from the OS neighbor cache. Search by adapter or MAC, or open a timeline from the Radar details. **Podsumowanie CSV / Summary CSV** exports counts per UTC day for the retained archive. **Wyczyść archiwum / Clear archive** removes the rows while keeping retention enabled. Setting retention to Off disables collection and deletes the rows.

Use **Sprawdź plik hosts / Check hosts file** in a device's details to see any local names configured for its IPv4 and IPv6 addresses. The result shows the file and time of the read. The app looks up only the selected entry and sends no DNS request.

## Background monitoring

Open **Ustawienia / Settings** and choose **Uruchom w tle / Start in background**. A separate process under the signed-in account keeps sampling after the window closes. Measurement history, retained details and device history follow their current consent and retention settings. Reopen AEGIS to attach to the same sampler. **Zatrzymaj proces w tle / Stop background process** ends it and returns the open app to window mode. The toolbar pauses the display in background mode and pauses sampling in window mode.

The Core uses the sampling profile selected when it starts. Restart background monitoring to apply a new interval or Eco setting. Events and notifications evaluated by the desktop require an open window.

Choose **Uruchamiaj po zalogowaniu / Start at login** to enable background startup and recovery on your account. Linux uses the systemd user manager. On Windows, Task Scheduler starts an AEGIS launcher that supervises Core. Use **Wyłącz autostart i zatrzymaj / Disable login startup and stop** to stop Core and remove the registration. The app preserves stored history and settings. Keep a portable executable or AppImage in its final location while startup is enabled.

If the sampler is unreachable while login startup remains enabled, use **Wznów Core / Resume Core** to start it again with the saved profile.

Open **Reverse lookup**, select one address and choose **Zapytaj resolver / Query resolver** to ask the operating system for a name. The OS may query its configured resolver, or answer from local sources. The app requires a recent entry on the same adapter. IPv6 link-local addresses need a scope and are excluded. Results stay in the detail view.

## Protection, DNS and power use

- **Ochrona → Sprawdź teraz** reads five local settings. The meter counts checks meeting their stated criteria out of the five available on that OS. An unavailable source is shown separately. This limited set of observations cannot establish overall device security. See [check coverage](docs/checks.md).
- **Diagnostyka → Odczytaj DNS** reads configured resolver addresses. Refresh to compare entries by address and source. Both readings stay in memory and can be cleared. AEGIS collects no domain history. A browser or VPN can use other servers.
- **Ustawienia → Tryb oszczędny** removes the small sparkline charts and motion and uses a minimum five-second sampling interval. When the webview reports the window as hidden, polling targets 20 seconds and avoids redrawing charts. Actual timers depend on the webview.
- Enable **System tray icon** in Settings to use its menu. **Keep window on close** also routes the window's close button to the tray on Windows and minimizes the window on Linux. Use **Open AEGIS** to restore the window or **Quit desktop** to exit the interface. Background monitoring has its own stop control in Settings.

## Local alerts

Use **Zdarzenia → Ustaw alerty** to opt into desktop notifications. Choose event types, exclude trusted devices, schedule quiet hours or snooze automatic messages for one hour. The test button ignores the schedule. System messages contain no hostnames, addresses, process names or resource values. Windows uses a temporary status icon. Linux needs a session notification service. OS settings can delay or suppress delivery.

Optional CPU, RAM, download and upload limits create a log entry after three consecutive qualifying readings. A sustained episode triggers once and rearms below 90% of the limit. Recording thresholds and sending desktop messages are independent. Events remain local and unverified by external services.

Start with `--eco` to try Eco for one session without changing the saved preference. The [stage report](docs/REPORT-0.12.0.pl.md) compares both profiles in short native launch tests.

## Measurement boundaries

- Application traffic uses deltas from Linux TCP payload counters and matches stable socket and process identities. Shared and unidentified sockets appear separately. Coverage depends on the kernel and accessible process files. The process chart is held in window memory. Windows and UDP measurement are pending.

- A dash means unavailable. A missing table generates a warning, and a missing TCP family invalidates the combined TCP count.
- AEGIS counts established TCP sessions, including local sessions. An open socket does not prove Internet reachability or malicious activity. The Overview ranking sorts by socket count. Open **Application traffic** for the separate Linux byte ranking.
- Transfer uses binary units per second and monotonic elapsed time. The combined view can count a packet twice across VPN and physical interfaces. Select a single adapter to isolate its counters.
- Windows uses IP Helper and PDH. Linux reads the current network namespace and maps visible socket inodes to accessible processes. Shared sockets show one visible owner. Sampling can miss very short connections.
- GPU coverage depends on the driver. Windows reports the busiest aggregated engine. Linux checks DRM busy counters, which some NVIDIA drivers do not expose. Disk and temperature readings refresh on a slower schedule.
- The active chart is in memory. Minimized windows request readings less often, subject to webview throttling. A running Core samples at the interval shown in Settings.

## Local data

No AEGIS telemetry, login, packet payload capture or automatic system changes. The default keeps history off. Optional SQLite storage includes timestamps, resource percentages, aggregate adapter rates and established TCP counts. From 0.5, reports include bytes observed between comparable adapter readings. The totals cover measured intervals only, through the last save. VPNs can count traffic more than once. Samples created by earlier versions have no volume totals. Aggregate exports exclude process lists and endpoints.

**Optional minute details** require a separate confirmation in Settings after enabling aggregate storage. Local SQLite may then include process names, PIDs, addresses and MACs. A snapshot holds up to 24 TCP groups and 24 devices. Click the timestamp in History to inspect it. Details expire after 24 hours. Turn the option off to delete them independently. AEGIS does not encrypt this database.

The event log keeps at most 100 entries in memory. Matching changes less than a minute apart share a counter. Up to 256 user-saved aliases and trust flags persist locally, keyed by adapter name and MAC. These labels carry no privileges. Forget a label in device details, or remove all in the Devices view. Aggregate history and labels are independent.

Read [Security and privacy](SECURITY.md) for storage paths and limitations. See [Project status](PROJECT_STATUS.md) for outstanding work and verified versions.

## Event archive

In **Zdarzenia / Events**, open **Archiwum / Archive** and confirm archival after enabling local history. AEGIS stores counts by minute and category. Select a saved event minute to view measurements from that hour. In History, the archive follows the selected date and hour. Export the entire selected day from Archive as CSV.

Archive is off by default. Storage follows the local history period. Disabling the archive deletes the saved event counts. Aggregate measurements and optional sample details have independent controls.

## Comparing reports

In **Raporty / Reports**, select 1, 7 or 30 local calendar days. Use **Porównaj z poprzednim / Compare with preceding** to show the immediately preceding period of the same length. The table shows both values and the selected period minus the preceding period. CPU, RAM and GPU differences are in percentage points.

Check sample counts and transfer coverage next to the dates. Traffic per observed hour uses the measured duration. Keep the existing export control for the selected period or use **CSV obu okresów / CSV for both periods** for aggregate rows labeled `current` or `previous`. Retention can leave part or all of an earlier window empty. With a retention ceiling of 30 days, a comparison of two 30-day windows cannot cover both windows fully.

## Development

Use Node.js 24, current stable Rust and the [platform prerequisites](docs/installation.md). Install the dependency graphs from both lock files.

```sh
npm ci
python scripts/country_db.py
python scripts/asn_db.py
npm run icons
npm test
npm run build
cargo test --release --locked --manifest-path src-tauri/Cargo.toml --lib
npm run tauri -- dev
```

[Verification guide](docs/verification.md) · [Private release process](docs/releases.md) · [Desktop pipeline](https://github.com/foidslayer1337/aegis/actions/workflows/desktop.yml)

The [release report](docs/REPORT-0.12.0.pl.md) includes measurements from two virtual machines. The app exceeded its memory target, and Linux CPU use under Xvfb needs further work.

Private development preview. No redistribution license is granted for the application. Third-party dependencies retain their respective licenses.

IP Geolocation by [DB-IP](https://db-ip.com/), Country Lite, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Simplified 1:110m map from [Natural Earth](https://www.naturalearthdata.com/), v5.1.2.

ASN data by [IPtoASN](https://iptoasn.com/) via [ip-location-db](https://github.com/sapics/ip-location-db), [PDDL 1.0](https://opendatacommons.org/licenses/pddl/1.0/).
