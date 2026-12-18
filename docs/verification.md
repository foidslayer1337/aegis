# Verification guide

## Automated checks

| Layer | What a passing run establishes | Boundary |
| --- | --- | --- |
| Frontend unit tests | Byte formatting, zero values, graph gaps, socket grouping, settings validation, adapter isolation, date boundaries, dual-stack grouping, missing tables, session changes, label validation, exact address filters, grouping, alert categories, thresholds, quiet hours, Eco cadence, coverage and DNS comparison | Pure calculations only |
| Rust library tests | Real CPU, RAM, interface deltas, socket ownership on a test loopback pair, UDP binding, counter resets, SQLite retention, native route/neighbor reads and manual check results against a real host | Each platform runs only its own native tests |
| UI integration | The production bundle renders a real Linux runner snapshot, all fourteen views fit at 1280 and 820 px, route and radar counts match, manual check and DNS controls, Eco, tray preference, pause, filters, search and translation respond, and a label survives reload and can be forgotten when devices are present | The test uses a fixed local IPC response and Chromium |
| Desktop smoke test | The built app launches and its webview receives and renders actual OS measurements over IPC for sixteen default ticks and eight Eco ticks, then the native test creates, updates and hides the tray icon | Windows runner and Linux Xvfb only |
| Packaging | Required file patterns exist and the release stage sees four build artifacts | Neither installer execution nor driver compatibility is covered |

Run the commands below from the repository root after installing the [prerequisites](installation.md).

```sh
npm ci
python scripts/country_db.py
python scripts/asn_db.py
npm run icons
npm test
npm run build
cargo test --release --locked --manifest-path src-tauri/Cargo.toml --lib
cargo run --release --locked --manifest-path src-tauri/Cargo.toml --example measure
```

The example measures ten two-second intervals after initialization. For the browser integration test, pass `-- measured.json` after the measurement command. The generated fixtures include a real snapshot, local protection and DNS results, and resolved IP addresses. These files can contain identifying information. Use an isolated machine and keep the fixtures out of Git. Install Chromium with `npx playwright install chromium` and run `node tests/ui.mjs`.

After packaging, install psutil in an isolated Python environment and run `python scripts/desktop_smoke.py`. The test passes a flag to the child process. The script runs the default and temporary Eco profiles, in sequence. The UI requests exit after sixteen default or eight Eco frames on the dashboard. Each run times out after 75 seconds if the signal never arrives. Use a clean test profile with the default interval.

## Polling cadence experiment

For an isolated scheduler test, use the actual `useMonitor` hook with a virtual clock. Supply an immediate successful IPC result, a fake document visibility event and a counter for snapshot state changes. Start one loop at t = 0 and advance time up to, but excluding, t = 60 seconds. Count the initial read. In the hidden case, hide immediately after that initial read.

| Configuration | Expected poll requests | Expected snapshot updates |
| --- | ---: | ---: |
| 2 s foreground | 30 | 30 |
| 2 s setting with Eco | 12 | 12 |
| Hidden after the first sample | 3 | 1 |

Make the document visible at 60 seconds and expect one immediate request. After unmount, check that the pending timer and listener are gone. This tests scheduling only. Real rates are lower when the IPC call takes time or the webview throttles background timers.

## Resource measurement

The collector example samples its own RSS and normalized process CPU. The launch test observes the release process and accessible descendants once per second, discards the first eleven seconds and records the mean CPU and mean/peak summed working sets. Shared pages can be counted more than once. When available, summed unique set size (USS) is reported separately. Services outside the process tree are excluded. Virtualized graphics can make CPU costs much higher than hardware-accelerated rendering.

The target of less than 150 MB RAM and 1–2% idle CPU needs a longer run on representative desktops. The short CI run cannot establish game impact or leak-free background use.

### Windows 11 and Fedora KDE Wayland

Install Python 3.10+ and psutil in an isolated Python environment. Open an installed build on the Overview page. Use its main process PID from Task Manager or System Monitor. For the Normal run use the default two-second interval, disable Eco, and keep the window visible. For the Eco run enable Eco or launch with `--eco`. Keep the display, desktop session, app settings, and background workload comparable across runs. Replace `1234` and `v0.10.0` with the actual PID and build of each run.

```sh
python scripts/benchmark.py desktop 1234 --build v0.10.0 --profile normal --scenario idle > idle-normal.json
python scripts/benchmark.py desktop 1234 --build v0.10.0 --profile eco --scenario idle > idle-eco.json
```

By default the command warms up for 30 seconds, then samples the process tree about once per second for 30 minutes. Use `--warmup` and `--seconds` to match both runs. The JSON reports normalized CPU, summed RSS, summed USS and measurement coverage. RSS can double-count shared pages. USS requires access to every measured process. CPU excludes intervals with inaccessible processes and may miss work from children that start or exit between readings. Services outside the tree are outside the measurement. The script attaches to an existing process and leaves it running. The build, profile and scenario labels come from the command line.

For gaming, capture the same scene with the same game settings, frame-time tool and duration with AEGIS closed, in Normal mode and in Eco mode. Keep the AEGIS window in the same state during both active captures, and record whether it was visible, minimized or hidden. If collecting app resources concurrently, set `--scenario gaming` and align the sampling windows across the active captures.

```sh
python scripts/benchmark.py frames --baseline baseline.csv --normal normal.csv --eco eco.csv > frame-comparison.json
```

Supply one game's consecutive, positive frame times in milliseconds per file. Use `--column` if the capture tool names its timing column differently. The result includes frame counts, summed frame times, median and nearest-rank p95 and p99. Positive differences mean frames took longer than in the baseline. Verify coverage and repeat the same scene before judging small differences. The script reads captures locally and exports only summary values.

## Before a stable release

1. On Windows 11 and Fedora KDE Wayland, compare visible rates with OS counters during a normal download. Repeat with a VPN, sleep/resume, a disconnected cable and a missing GPU driver. Verify the initial gap after a reset.
2. Check CPU and memory against Task Manager or System Monitor after two minutes. Record the adapter selection, refresh rate, driver and display scaling.
3. On a disposable profile, enable one-day history, wait two minutes, restart, and check the local date. Export the day and inspect the header. Check cancellation before testing the delete confirmation.
4. Test focus order, Ctrl + K, screen scaling, reduced motion and keyboard-only operation in both languages.
5. Install, upgrade and remove the packages on clean test systems. Inspect retained data separately. Exercise a long minimized session and a controlled game workload, with and without AEGIS. Compare median and tail frame times.
6. Compare the radar to OS cache entries, including a dual-stack device. Label an entry, restart, search by alias and verify Forget and Clear. Disconnect and resume. Confirm no stale entry is presented as proof of connectivity. Check configuration guidance offline and with a VPN.
7. Check the tray on a real Windows desktop and a Fedora KDE session. Use the menu to hide or minimize, restore and exit. Under each language, toggle it off and on and restart. Test a desktop without a tray host too.
8. Compare all reported system values with the corresponding OS tools. Verify absence of automatic DNS reads, reload with unavailable sources and compare the two Eco settings on the same hardware.
9. Enable notices and send a manual test on real desktops. Verify quiet hours, trusted-device filtering, unavailable services, the absence of private details and a return to the disabled state. CI verifies the native message format, cooldown, alert logic and UI controls. Display by the user's OS remains a separate acceptance check.
10. Review security boundaries, bundled license notices, signing and recovery before promoting any preview to stable.

## Reports and minute history

The measurement example uses an in-memory SQLite database. It exports a single native sample in a 24-slot UTC window. On Linux, `python scripts/verify_report.py` compares the numeric JSON and CSV fields and checks a one-page PDF with Poppler (`poppler-utils`). The browser test uses a stub IPC bridge to verify the report controls, all formats, hour navigation, saved details and the separate consent and deletion controls. In production the period boundaries are local. Test spring and autumn transitions with `TZ=Europe/Warsaw npm test`.

On a disposable profile try enabling history, collecting two samples and verifying that old aggregate rows remain without details. Confirm detail logging and wait for a fresh observation. Check the timestamp, disable details and verify that aggregate history remains. Turn off history to clear all retained rows. Exports are independent.

## Connection map and topology

Run `npm test` for endpoint grouping, IP family and process filters, map dimensions and route joins. Native tests check search boundaries, missing ranges, private and special-use ranges, and real indexed IPv4 and IPv6 entries. On Linux, Chromium opens the live and retained map and the adapter tree from a native runner snapshot. Layout is checked at 1280 and 820 pixels.

IP Intelligence tests also check actual AS numbers for IPv4, IPv6 and mapped IPv6, no public attribution for local or special addresses, and rejection of hostnames and malformed inputs. The browser test uses the Rust lookup fixture for manual inspection while sampling is paused and for deep links when the runner has remote endpoints.

The native range check verifies that the resolved record contains the input for IPv4 and IPv6. Chromium verifies the displayed range, the jump to a matching socket filter and both app commands. The exact-IP filter tests include expanded IPv6 and IPv4-mapped endpoints.

TCP observation tests exercise fresh and repeated samples, gaps, resets, partial TCP data, duplicate rows and reused identity. The collector example holds a real loopback connection during UI fixture generation. Chromium reads the resulting observation time after filtering to that socket at both window widths, with sampling paused.

## Analyst, audit and backup

The native tests use a loopback fixture to verify result bounds and redirect rejection. The UI test confirms the model list is requested by an explicit action and that the submitted evidence matches its preview. This test substitutes a response for an actual model. The collector produces audit export fixtures from real OS readings. Poppler renders the audit PDF and Python checks outcome and source values against CSV and JSON. Browser coverage includes settings backup export, file selection, preview and restore.

## Keyboard and package verification

The UI scenario checks alias search, arrow movement, palette dismissal, filter focus and saved compact spacing. The hosted Windows package smoke test runs the per-user NSIS installer. On Linux, it checks RPM metadata and extracted payload startup, then opens the extracted AppImage through its AppRun entry point. The sustained Eco run waits for 48 live readings and reports RSS change. Fedora KDE Wayland and gaming workload measurements require physical systems.

## Event archive verification

Rust tests cover explicit consent, rejecting a batch recorded before consent, idempotent same-timestamp writes, reopening the database, retention and deletion. The TypeScript tests verify fixed numeric batches and filter behavior. Browser tests use controlled archive responses to check opt-in confirmation, day and category filters, CSV, linking to the selected history hour and disabling the archive. The native runner repeats startup and package checks. No runner hostnames, raw endpoint information or fixture databases are published.

On-demand audit comparison is tested with unchanged values, changed values, missing data and changed sources. A browser fixture exercises the transition from a readable check to an unavailable reading. Both readings remain in memory.

## Adjacent report windows

TypeScript tests cover calendar boundaries across daylight saving and year changes, unavailable earlier windows, normalized traffic and missing versus measured zero. Rust tests check window adjacency, a pair of queries against SQLite and the combined CSV. Chromium uses fixed comparison values to verify missing data, raw and normalized differences, CSV navigation and narrow-window layout. Native package probes launch the binaries built by CI.
