# AEGIS Project Status

| Field | Status |
| --- | --- |
| Current source version | Desktop 0.16.0 development preview |
| Current milestone | 03 · Application Traffic Monitor · Linux TCP implementation, pending native validation |
| Last published versions | Desktop [0.15.0](https://github.com/foidslayer1337/aegis/releases/tag/v0.15.0), Android [0.1.0](https://github.com/foidslayer1337/aegis/releases/tag/companion-v0.1.0) |
| Last verified desktop build | 0.15.0, source `9b89d8f3bde73abcf3ffce64ef82fd49e0bba014`, [Windows and Linux release checks](https://github.com/foidslayer1337/aegis/actions/runs/50657393358) |

## Completed or tested

- VERIFIED in 0.13.0 · Passive IPv4/IPv6 collection from the OS, per-adapter topology, explicit aliases, offline ASN and country lookups, terminal workspace.
- VERIFIED in 0.14.0 · Session history across incomplete or failed table reads. Incomplete reads preserve earlier entries and do not establish device alerts.
- VERIFIED in 0.14.0 · Coverage and status filters, uncertainty indicators on the radar, and validated JSON serialization of the filtered inventory.

## Partial work and remaining tasks

- IMPLEMENTED for 0.16.0 · Linux TCP payload counter provider, process ranking, filtered RX/TX chart and short in-memory history. Application bytes counted by the kernel on a controlled loopback stream match the test payload. End-to-end socket dump verification requires a Linux host with network diagnostics access. The Windows provider, UDP, long-term retention and traffic alerts remain open.
- VERIFIED in 0.14.2 · Device archive with its own retention, first and last observations, hour drill-down, deletion and identifier-free summary export.
- VERIFIED in 0.14.2 · On-demand system hosts file lookup for the selected Radar entry.
- IN PROGRESS · Device states represent OS table evidence. Reachability of absent devices stays unknown.
- VERIFIED in 0.14.1 · [PR #4](https://github.com/foidslayer1337/aegis/pull/4) · Offline registration lookup from user-selected MAC registry CSV files. The branch passed 46 TypeScript tests and a focused browser test. [Windows and Linux CI passed](https://github.com/foidslayer1337/aegis/actions/runs/50419471497).
- VERIFIED in 0.14.3 · [PR #5](https://github.com/foidslayer1337/aegis/pull/5) · User-initiated reverse lookup for one selected recent neighbor. [Windows and Linux CI](https://github.com/foidslayer1337/aegis/actions/runs/50623318859) passed on the feature branch.
- NOT STARTED · Optional IP reputation.
- VERIFIED · Milestone 01 passive Radar scope for 1.0. Active discovery and remote service enumeration are deferred. Optional IP reputation remains open.
- VERIFIED in 0.15.0 · Opt-in user Core, continued sampling after a client exits, local IPC, exclusive SQLite writer and desktop start/stop controls.
- IMPLEMENTED for 0.15.1 · Opt-in Windows Task Scheduler and systemd user startup and crash recovery. On Windows, the scheduled AEGIS launcher supervises the sampler in a Job Object. The stop action requests graceful shutdown and removes the Core registration.

## Test results and blockers

- 0.16.0 preview · Debian VM passed 48 frontend tests, the production build and five targeted Rust tests for application traffic. A controlled browser fixture covered ranking, range, filtering, PID drill-down and unavailable counters. The native Linux loopback probe reached the collector and failed at netlink access with `Operation not permitted`. The real TCP_INFO counters agreed with both known payloads in the independent socket test.
- 0.15.1 development branch · Added opt-in close-to-tray on Windows and close-to-minimize on Linux. Browser fixtures checked legacy defaults, opt-in, reload, tray disablement and registration failure at 820 and 1280 px. Rust tests verified the default close policy and legacy backup format. Native desktop compilation on the VM is blocked by missing GLib and GTK development libraries. Verify the close button, restore menu and quit behavior on Windows and Fedora KDE Wayland before marking the roadmap item complete.
- 0.15.1 continued verification · Eight release-mode Core tests passed in a Debian execution environment. They covered recovery with real child processes and an on-disk SQLite reopen, the retry limit, stopping after startup consent is withdrawn, framed requests over preconnected Unix sockets, and cleanup after a failed Linux unit reload. The frontend build and 46 tests passed. A browser fixture tested **Resume Core**, preserved startup configuration, and removal. The full suite hit two host networking failures and the cross-process lifecycle test could not bind its Unix socket. Native desktop and OS scheduler testing remains open for this branch.
- 0.15.1 candidate · The first [Desktop run](https://github.com/foidslayer1337/aegis/actions/runs/50667221839) verified registration, forced-exit recovery and removal on Linux. Windows installed and started the task, but the sampler stayed down after the forced exit. The follow-up candidate `d595b24e081aa33b4c54024dcbeb855be87ed69f` adds a Windows launcher that restarts the sampler. Frontend tests, build, browser controls, isolated Rust tests and a Windows-target type check passed locally. GitHub blocked both jobs in the [follow-up Desktop run](https://github.com/foidslayer1337/aegis/actions/runs/50669340625) before allocating runners, citing account payments or the Actions spending limit.
- 0.15.0 · Frontend build, 46 TypeScript tests, browser controls and isolated Rust Core tests passed. The [desktop workflow](https://github.com/foidslayer1337/aegis/actions/runs/50655578139) and [publishing workflow](https://github.com/foidslayer1337/aegis/actions/runs/50657393358) ran the cross-process lifecycle test on Windows and Linux. The workspace restricts Unix socket and netlink bindings.

- 0.14.3 · 46 frontend tests, an isolated resolver and browser test, and a Windows-target type check passed. The [desktop workflow](https://github.com/foidslayer1337/aegis/actions/runs/50625282840) verified the application commit. The [publishing workflow](https://github.com/foidslayer1337/aegis/actions/runs/50627298894) compiled and ran the full platform suites on the tagged commit after checking that its build files matched the desktop run.
- 0.14.2 · Frontend tests, production build and a focused browser test passed. The browser test covered hosts lookups, archive consent, the Radar-to-timeline shortcut, search, CSV, clearing and disabling.
- 0.14.2 · Nine isolated Rust tests and a separate on-disk reopen and purge test passed. The [desktop workflow](https://github.com/foidslayer1337/aegis/actions/runs/50623224753) and [publishing workflow](https://github.com/foidslayer1337/aegis/actions/runs/50625016901) verified both platforms.
- 46 TypeScript tests passed in 0.14.1, including 43 from 0.14.0. Type checking and the Vite production build passed. A browser test with a controlled IPC fixture covered pagination, filtered export, dual-stack addresses, saved labels, pause and partial reads at 820 and 1,280 pixels.
- Native JSON validation and Linux parser tests passed in isolation. The live LAN test is blocked by workspace netlink permissions. Full Tauri compilation is blocked locally by missing GTK and GLib development libraries. Both platform builds passed on the [0.14.1 Desktop workflow](https://github.com/foidslayer1337/aegis/actions/runs/50421756679). The [publishing workflow](https://github.com/foidslayer1337/aegis/actions/runs/50424761976) rechecked installers and package digests.
- See [Known issues](KNOWN_ISSUES.md) and [Decision log](docs/DECISIONS.md).

## Exact next action

Run the native scheduler, recovery and removal checks on the final release candidate in Windows and Linux user sessions. Field verification remains on Windows 11 and Fedora KDE Wayland. See [the next tasks](NEXT_TASKS.md).
