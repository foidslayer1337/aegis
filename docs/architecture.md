# Architecture decision record · 2026-12-16

## Trust boundaries

A Tauri 2 desktop process owns the sampler and storage. One bundled React view requests typed snapshots over IPC. No listening web server in production. No remote UI, shell plugin, packet contents, API tokens or privileged helper. Operating system names and addresses are untrusted text. Maintain separate lifetimes for observations, preferences and opt-in history. A missing measurement must be distinct from zero.

A shared Rust sampler reads cumulative byte counters and uses monotonic elapsed time. Each adapter has its own baseline. Counter resets and the first sample leave a gap. Tunnel and physical traffic can overlap. Socket ownership comes from local OS tables, never from probing another machine. A process may exit in the time between observations. A listener is not evidence that a remote computer can reach the port.

## Technology review

| Component | License and compatibility | Decision |
| --- | --- | --- |
| [Rust](https://github.com/rust-lang/rust#license) and [Tauri 2](https://github.com/tauri-apps/tauri) | MIT or Apache-2.0 for the main projects. WebView2 on Windows and WebKitGTK 4.1 on Linux. [Toolchain requirements](https://v2.tauri.app/start/prerequisites/) | Reuse the platform webview. Test both rendering engines separately. |
| [React](https://github.com/facebook/react/blob/main/LICENSE) and [TypeScript](https://github.com/microsoft/TypeScript) | MIT and Apache-2.0 respectively | The compiler runs at build time. Bundle the UI and icons locally. |
| [sysinfo](https://github.com/GuillaumeGomez/sysinfo) | MIT, Windows and Linux backends | Reuse collectors across ticks and query only the needed fields. |
| [SQLite](https://sqlite.org/copyright.html) and [rusqlite](https://github.com/rusqlite/rusqlite) | Public domain engine, MIT binding | Bundle the engine to align SQL support. Use bounded aggregate history without endpoint identifiers. |
| [libpcap](https://github.com/the-tcpdump-group/libpcap/blob/master/LICENSE) | BSD terms with notices | Deferred. No raw capture privileges in the desktop app. |
| [Npcap](https://npcap.com/oem/) and [Nmap](https://nmap.org/npsl/) | Separate restricted redistribution terms and NPSL | Neither is included. OS metadata covers this milestone without extra drivers. Review rights before any future integration. |
| [Ollama](https://github.com/ollama/ollama/blob/main/LICENSE) | MIT, individual models have separate terms | Deferred. Require an explicit selection of data and model before any analysis. No command execution. |

This review covers the named projects. Audit bundled transitive notices and signing before public release.

## Linux distribution

Start with [RPM](https://v2.tauri.app/distribute/rpm/) and [AppImage](https://v2.tauri.app/distribute/appimage/). Under [Flatpak](https://docs.flatpak.org/en/latest/sandbox-permissions.html), sharing a network namespace does not provide a complete host process view or capture capabilities. Host filesystem access does not remap reserved paths such as /proc. A separate narrow, authenticated host service or an explicitly limited client needs its own security review. Do not grant blanket devices, host command execution or unrestricted session bus access to make numbers appear.

## Runtime flow

The React view schedules a poll after the previous invocation completes. At most four queued IPC requests can reach the native worker. A worker thread owns the OS collector, GPU query and database. A bounded response wait keeps the application responsive if a platform call hangs. The UI shows the last observed timestamp and reports an error on failure. Resuming clears the baseline and live graph.

| Component | Responsibility |
| --- | --- |
| `src-tauri/src/main.rs` | IPC, request queue, storage path resolution and numeric CSV export |
| `src-tauri/src/lib.rs` | Shared snapshot model, process normalization and sampling schedule |
| `src-tauri/src/rate.rs` | Per-interface deltas with reset detection |
| `src-tauri/src/windows.rs`, `linux.rs`, `sockets.rs` | Local endpoint and ownership observations |
| `src-tauri/src/lan.rs` | Read Windows IP Helper or Linux neighbor and route tables at a slower cadence |
| `src/lan.ts` | Group records, maintain session state, compare snapshots and validate local labels |
| `src/Devices.tsx`, `src/Insights.tsx` | Radar, details, diagnostics, session event history and overview counters |
| `src-tauri/src/gpu.rs` | Optional GPU engine or DRM samples |
| `src-tauri/src/history.rs` | SQLite schema, retention and bounded reads |
| `src/useMonitor.ts` | Sequential polling, pause, recovery and temporary history |
| `src/model.ts` | Display calculations and settings validation |
| `src/main.tsx`, `views.tsx`, `charts.tsx` | Navigation, controls, tables and accessible chart labels |

Performance decisions include 30-second storage and sensor refreshes, a 15-minute rolling UI history, 50-row table pages, a 20-second hidden-window cadence and optional 5 or 10 second foreground sampling. Each rate uses the interval between samples. A missing adapter or a decreasing byte counter does not become a burst of bandwidth. The next valid interval restores the measurement.

## Local network observations

Windows reads GetIpNetTable2 and GetIpForwardTable2. Native table allocations are released with FreeMibTable. Linux executes the system ip binary with fixed arguments and cleared environment. A failed neighbor read falls back to IPv4 ARP when available. The Linux route table represents simple default routes on the main table. Policy routing and multipath details are outside this preview. The displayed metric is the per-route value.

The UI groups IPv4 and IPv6 unicast entries by adapter name and six-byte MAC. Up to 1,024 current address records and 1,280 grouped current or recent devices are retained. Absent entries age out after eight hours on successful updates. Only the current page is drawn. A failed read cannot establish departures. New entries are compared only after a baseline. Trust is descriptive and MAC addresses can be reassigned or randomized.

Gateway events compare the set of displayed default adapters, families and next hops, ignoring metric-only changes. Wildcard TCP listener events compare the visible PID and local socket. A change of owner visibility may create another observation. The last 100 grouped changes live only in webview memory. Identical event kind, device, subject and detail within one minute of the most recent occurrence update a single entry and its count. Configuration checks use only local interface and route evidence.

## On-demand observations and window lifecycle

The React view invokes `read_checks` and `read_dns` only from explicit controls. Both use a shared single-query guard, run on the blocking pool and return structured data independently of live sampling. Fixed source names and criteria are documented in [check coverage](checks.md). Successful reads replace prior state and failed queries clear stale state. No new SQLite columns or CSV fields are needed.

The tray menu is implemented natively using Tauri. A saved preference applies when AEGIS starts. The user can restore or close the desktop via the menu. Linux minimizes the window to keep it accessible without a panel indicator. The render test checks icon creation, menu replacement and hiding via the native API.

The desktop starts the background Core as a separate user process on request. The Core owns the collector and history writer under a shared profile lock and serves the latest sample over authenticated local IPC. Closing a client leaves the Core running. Its lifecycle test opens a second client after a history sample lands while the first client is closed, then stops the process and verifies that the profile can be opened in window mode.

When the document is hidden, the polling loop collects in-memory changes without rendering the charts on every tick. Foreground visibility triggers a fresh read without overlapping a pending request. Eco mode limits foreground requests to at most one per five seconds during uninterrupted sampling. Short-lived events may be missed between samples.

## Event handling and notifications

Use the in-memory event queue for both the UI and notification eligibility. The sampler evaluates fresh entries when the document is hidden too. The UI ignores repeat groups, applies opt-in categories, trust labels, snooze and local quiet hours, and requests at most one automatic notice per minute. A native 12-second cooldown applies to all attempts. There is no delayed queue of muted notices. Threshold checks reset after missing readings, a restart, a limit change or a gap over 30 seconds.

Linux uses [GIO](https://gtk-rs.org/gtk-rs-core/stable/latest/docs/gio/) with a typed [freedesktop notification](https://specifications.freedesktop.org/notification/latest/protocol.html). Windows uses [Shell_NotifyIconW](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shell_notifyiconw) with a fixed message and an ephemeral icon. The system can suppress delivery. Notifications do not require a separate online service. No endpoint detail is put into the native message.

## Additional dependencies

[Lucide](https://lucide.dev/license) supplies component icons under its ISC license. [Vite](https://github.com/vitejs/vite) is an MIT-licensed build tool. [Playwright](https://github.com/microsoft/playwright) is used only in testing. The shield is a project-specific SVG. Exact package resolutions live in `package-lock.json` and `src-tauri/Cargo.lock`.

## Calendar reporting and sensitive observations

The UI computes adjacent UTC boundaries from local calendar dates and supplies the offset for each label. The SQLite worker validates the bounds and counts available CPU, RAM and GPU observations independently. The report view weights averages by those counts. The PDF, JSON and CSV writers consume native aggregate rows, with fixed headings and no user-controlled text fields.

The volume accumulator requires valid adapter rates, matching interface names, increasing counters and a bounded interval. A pause or gap above 30 seconds discards the unfinished batch. The next retained timestamp receives the entire batch, so an interval can cross a calendar boundary. The first reading and missing coverage remain unknown.

Minute details use separate consent, a 24 KiB row bound and a strict 24-hour read window. Up to 24 established TCP groups and 24 observed neighbors are retained per snapshot. Only the selected timestamp is fetched. The worker prunes on startup, configuration and saved samples. The profile owner must protect the local SQLite file and backups.

## Country index and interface topology

A build-time script validates the upstream CSV checksum, row count, country code syntax and strictly sorted non-overlapping ranges for IPv4 and IPv6. Rust performs a binary search on packed intervals in the executable. Region classification distinguishes local, private, special and unknown endpoints. The desktop map uses the 1:110m Natural Earth projection and country label positions. It is loaded when requested.

IP Intelligence shares the country lookup and range classifications with the map. An independent build-time conversion packs the June 2026 IPtoASN snapshot pinned by the npm lockfile. IPv4 and IPv6 intervals point to deduplicated AS records, so the lookup reads a range and one record from application data. The IPC command accepts a single IP literal or socket endpoint. Results stay in the view for the current visit. The feature makes no network requests and writes no lookup history. Country and AS attribution can be stale and describe independent dataset snapshots. Geography, ownership of a specific machine and reputation require other evidence.

The collector measures TCP observation time from the first to the latest matching established row in a continuous series of fresh socket inventories. Matching uses the endpoints, available process identity and the Linux socket inode when available. A missing row, changed identity, incomplete TCP inventory, explicit restart or gap of at least 30 seconds starts a new observation. Cached Eco inventories retain the previous measurement. Reusing the same observable identity between samples can hide a reconnect. The timing stays in the live snapshot and is kept out of stored history and exports.

The adapter tree joins current OS route and neighbor observations by interface and exact gateway address. A route can have no next hop or no unique matching neighbor. Lines stand for adapter membership. Traffic totals stay separate from country and topology counts.

During a partial neighbor read, the Radar keeps older session entries with unknown current evidence. Only rows with evidence from the current table can appear in the adapter tree. A complete reading after a collection gap establishes a new notification baseline.

The inventory JSON uses schema `aegis.inventory.v1`. Its `observed_at` is the latest table read timestamp. The `coverage` field uses `complete`, `partial` or `unavailable`. The current polling status is recorded independently as `sampling`. Each device contains the adapter, MAC, local label and trust annotation, `first_seen`, `last_seen`, evidence state and an array of addresses. All timestamps are in Unix milliseconds.

## Explicit local Ollama requests

Ollama is separate from the desktop sampler. A numeric schema bounds the observation type and prevents passing network addresses, log messages or free-form user input. Requests use fixed routes from the [Ollama API](https://docs.ollama.com/api/chat). AEGIS requires a locally listed model entry and makes one request at a time. Model output stays in the view and cannot trigger operations. Set the Ollama service to local-only mode separately.

The audit exporter uses the last matching native audit snapshot and file names chosen by the app. Preference backups use `aegis.settings.v1`. UI import limits the entire file and previews the selected settings. Native export validates and serializes the same field set.

## Keyboard palette and inventory cadence

The command palette matches fixed view aliases and actions locally and searches memory for device and process entries. Each option has a stable ID for selection. It uses a native modal dialog, with focus restoration on dismissal. The monitoring status bar displays the last live sample without initiating a second poll.

Eco refreshes the process list and local socket table together after at least 14 seconds. This keeps cached owner names and sockets from different refresh intervals out of the same view. The sampling timestamp and inventory timestamp are displayed separately. Metric polling remains independent.

## Event archive

The frontend already derives observation categories from sampled changes. The archive uses the ungrouped observations and threshold events to count occurrences. The SQLite worker accepts only eight bounded numeric counts for a recent sample timestamp. Consent stays in SQLite and each stored minute/category row tracks its last accepted sample time to suppress duplicate batches. An archive write failure can leave a gap and is shown separately from the monitoring error.

The query requires a bounded local date or hour. Its range and retention check use UTC milliseconds. Local dates and repeated hours are presented with time offsets. Disabling history clears the archive and consent within the same transaction. The archive and optional minute details use separate tables and opt-in controls.

## Calendar comparison

The UI derives a preceding window of the same number of local calendar days as the selected report. Each boundary comes from local dates, including days with 23 or 25 hours. The native worker rejects invalid or non-adjacent windows and reads both from one SQLite transaction. Raw volume and rates per observed hour are displayed separately. Missing data yields no difference. CPU, RAM and GPU differences use sample-weighted averages in percentage points. The combined CSV reuses the native report fields with a window column.

## Application TCP measurement

On Linux the collector uses the read-only `NETLINK_SOCK_DIAG` interface and requests `INET_DIAG_INFO` for established IPv4 and IPv6 TCP sockets. A delta requires a matching socket cookie, inode and endpoint pair in two comparable snapshots. Visible ownership comes from the existing process descriptor inventory and is scoped to the observed PID and process start time. Sockets shared by multiple visible processes are kept out of the ranking. Each dump has time and row limits. An incomplete address family contributes no deltas until it has another baseline. [Linux socket diagnostics](https://www.man7.org/linux/man-pages/man7/sock_diag.7.html)

The dashboard derives rates from monotonic elapsed time. The numerator is received and acknowledged application payload. It excludes retransmission overhead, UDP, and connections missed between snapshots. A loopback transfer can be observed at both local endpoints. The per-process view retains up to 15 minutes of sampled intervals in window memory. Persistent aggregate adapter reports use their existing data source.

Linux socket diagnostics fit the passive TCP preview without adding a privileged process. A future Linux provider for wider coverage needs a separate evaluation of BPF hooks, attach privileges, identity at sampling time and lost events. A Windows provider still needs an ETW prototype that verifies payload semantics, event loss and whether the session can run within an appropriate user or broker boundary. WFP packet interception is outside this preview. [Windows TCP/IP ETW events](https://learn.microsoft.com/en-us/windows/win32/etw/tcpip)

Run the end-to-end loopback check on Linux with `cargo run --release --locked --no-default-features --manifest-path src-tauri/Cargo.toml --example traffic_probe`. It sends 32 KiB and 16 KiB over one connection and expects 49,152 bytes for each direction when both endpoints belong to the same PID. The lower-level test checks the two socket counters directly.
