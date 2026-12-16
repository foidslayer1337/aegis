<p align="center"><img src="assets/mark.svg" width="82" height="82" alt="AEGIS shield"></p>

# AEGIS

**Know your system. Control your network.**

[![Desktop](https://github.com/foidslayer1337/aegis/actions/workflows/desktop.yml/badge.svg)](https://github.com/foidslayer1337/aegis/actions/workflows/desktop.yml)

A local-first desktop monitor for Windows 11 and Linux. Follow a burst of network traffic, identify applications holding TCP connections, review devices your OS has encountered, and inspect system load without sending your activity to a service.

[Download 0.2.0](https://github.com/foidslayer1337/aegis/releases/tag/v0.2.0) · [Raport po polsku](docs/REPORT-0.2.0.pl.md) · [Install and build](docs/installation.md) · [Architecture](docs/architecture.md) · [Roadmap](docs/roadmap.md) · [Changes](CHANGELOG.md)

## Desktop preview · 0.2.0

| View | What you can do |
| --- | --- |
| Overview | Follow CPU, memory, available GPU counters and established TCP sessions. Select an application to inspect its sockets. |
| System | Sort processes by CPU, RAM or PID. Review disks, available temperature readings and uptime. Select a process to match its PID in Connections. |
| Live traffic | Inspect download and upload rates per adapter. Hover the chart to read a sample. Export the visible window as CSV. |
| Connections | Filter local TCP and UDP sockets by address, name, PID, protocol or state. Type `pid:123` to match one PID or `ip:192.0.2.1` for an exact local or remote IP. |
| Devices | Explore a passive neighbor radar, filter by adapter or status and give a device a local alias or trust label. Select an address for matching sockets. |
| Diagnostics | Review adapter addresses and default routes with troubleshooting guidance for missing data, link-local addresses and missing routes. |
| Events | Follow new and returning entries, default gateway changes and newly observed wildcard TCP listeners. Use the bell to check recent changes. |
| History | Enable local snapshots in Settings, choose a calendar date, and export the day's retained aggregate measurements. |
| Settings | Switch between Polish and English, choose emerald or blue, reduce motion and adjust sampling or history retention. |

The default UI is Polish. Switch to English under **Ustawienia → Język**. Press **Ctrl + K** for global search. Use **Space** outside controls or the pause button to suspend sampling. Resuming starts a new chart. The first reading establishes a baseline.

## Reading the radar

Select **Urządzenia** to see a page of up to eight devices. Click a node to inspect its IPv4 and IPv6 addresses. The first and last times refer to observations of the OS table. An entry can remain cached after a device is disconnected. Unobserved devices can be missing. Spacing and dashed lines are illustrative. No active probes, DNS lookups, network topology inference or distance measurements are used.

The cache refreshes on the first poll at least 15 seconds after the previous read. Use **Diagnostyka** for IP configuration and **Zdarzenia** for the session log. An unknown device or a newly observed listener is a reason to check context. Neither implies an attack. Internet and DNS reachability are untested.

## Measurement boundaries

- A dash means unavailable. A missing table generates a warning, and a missing TCP family invalidates the combined TCP count.
- AEGIS counts established TCP sessions, including local sessions. An open socket does not prove Internet reachability or malicious activity. Active application ranking uses socket counts. Per-application byte attribution is outside this version.
- Transfer uses binary units per second and monotonic elapsed time. The combined view can count a packet twice across VPN and physical interfaces. Select a single adapter to isolate its counters.
- Windows uses IP Helper and PDH. Linux reads the current network namespace and maps visible socket inodes to accessible processes. Shared sockets show one visible owner. Sampling can miss very short connections.
- GPU coverage depends on the driver. Windows reports the busiest aggregated engine. Linux checks DRM busy counters, which some NVIDIA drivers do not expose. Disk and temperature readings refresh on a slower schedule.
- The active chart is in memory. Minimized windows request a slower cadence, subject to webview throttling. Closing the window ends collection.

## Local data

No AEGIS telemetry, login, packet payload capture or automatic system changes. The default keeps history off. Optional SQLite storage includes timestamps, resource percentages, aggregate adapter rates and established TCP counts. History contains discrete samples, not daily transfer totals. IPs, socket owners and process lists stay out of SQLite and CSV.

The event log keeps at most 100 entries in memory. Up to 256 user-saved aliases and trust flags persist locally, keyed by adapter name and MAC. These labels carry no privileges. Forget a label in device details, or remove all in the Devices view. Aggregate history and labels are independent.

Read [Security and privacy](SECURITY.md) for storage paths and limitations. The [roadmap](docs/roadmap.md) describes the unimplemented work, including security scoring, DNS visibility, tray integration and a sandbox-aware Flatpak client.

## Development

Use Node.js 24, current stable Rust and the [platform prerequisites](docs/installation.md). Install the dependency graphs from both lock files.

```sh
npm ci
npm run icons
npm test
npm run build
cargo test --release --locked --manifest-path src-tauri/Cargo.toml --lib
npm run tauri -- dev
```

[Verification guide](docs/verification.md) · [Desktop pipeline](https://github.com/foidslayer1337/aegis/actions/workflows/desktop.yml)

The [release report](docs/REPORT-0.2.0.pl.md) includes measurements from two virtual machines. The app exceeded its memory target, and Linux CPU use under Xvfb needs further work.

Private development preview. No redistribution license is granted for the application. Third-party dependencies retain their respective licenses.
