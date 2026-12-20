# AEGIS Project Status

| Field | Status |
| --- | --- |
| Current source version | Desktop 0.14.3 |
| Current milestone | 01 · Network Intelligence · IN PROGRESS |
| Last published versions | Desktop [0.14.3](https://github.com/foidslayer1337/aegis/releases/tag/v0.14.3), Android [0.1.0](https://github.com/foidslayer1337/aegis/releases/tag/companion-v0.1.0) |
| Last verified desktop build | 0.14.3, source `9553f898ff05bef20593b4982099794a94d82eee`, [Windows and Linux release checks](https://github.com/foidslayer1337/aegis/actions/runs/50627298894) |

## Completed or tested

- VERIFIED in 0.13.0 · Passive IPv4/IPv6 collection from the OS, per-adapter topology, explicit aliases, offline ASN and country lookups, terminal workspace.
- VERIFIED in 0.14.0 · Session history across incomplete or failed table reads. Incomplete reads preserve earlier entries and do not establish device alerts.
- VERIFIED in 0.14.0 · Coverage and status filters, uncertainty indicators on the radar, and validated JSON serialization of the filtered inventory.

## Partial work and remaining tasks

- VERIFIED in 0.14.2 · Device archive with its own retention, first and last observations, hour drill-down, deletion and identifier-free summary export.
- VERIFIED in 0.14.2 · On-demand system hosts file lookup for the selected Radar entry.
- IN PROGRESS · Device states represent OS table evidence. Reachability of absent devices stays unknown.
- VERIFIED in 0.14.1 · [PR #4](https://github.com/foidslayer1337/aegis/pull/4) · Offline registration lookup from user-selected MAC registry CSV files. The branch passed 46 TypeScript tests and a focused browser test. [Windows and Linux CI passed](https://github.com/foidslayer1337/aegis/actions/runs/50419471497).
- VERIFIED in 0.14.3 · [PR #5](https://github.com/foidslayer1337/aegis/pull/5) · User-initiated reverse lookup for one selected recent neighbor. [Windows and Linux CI](https://github.com/foidslayer1337/aegis/actions/runs/50623318859) passed on the feature branch.
- NOT STARTED · Optional IP reputation.
- BLOCKED · Active discovery and remote port and service enumeration. No acceptance result exists for those items. Milestone 01 remains open.

## Test results and blockers

- 0.14.3 · 46 frontend tests, an isolated resolver and browser test, and a Windows-target type check passed. The [desktop workflow](https://github.com/foidslayer1337/aegis/actions/runs/50625282840) verified the application commit. The [publishing workflow](https://github.com/foidslayer1337/aegis/actions/runs/50627298894) compiled and ran the full platform suites on the tagged commit after checking that its build files matched the desktop run.
- 0.14.2 · Frontend tests, production build and a focused browser test passed. The browser test covered hosts lookups, archive consent, the Radar-to-timeline shortcut, search, CSV, clearing and disabling.
- 0.14.2 · Nine isolated Rust tests and a separate on-disk reopen and purge test passed. The [desktop workflow](https://github.com/foidslayer1337/aegis/actions/runs/50623224753) and [publishing workflow](https://github.com/foidslayer1337/aegis/actions/runs/50625016901) verified both platforms.
- 46 TypeScript tests passed in 0.14.1, including 43 from 0.14.0. Type checking and the Vite production build passed. A browser test with a controlled IPC fixture covered pagination, filtered export, dual-stack addresses, saved labels, pause and partial reads at 820 and 1,280 pixels.
- Native JSON validation and Linux parser tests passed in isolation. The live LAN test is blocked by workspace netlink permissions. Full Tauri compilation is blocked locally by missing GTK and GLib development libraries. Both platform builds passed on the [0.14.1 Desktop workflow](https://github.com/foidslayer1337/aegis/actions/runs/50421756679). The [publishing workflow](https://github.com/foidslayer1337/aegis/actions/runs/50424761976) rechecked installers and package digests.
- See [Known issues](KNOWN_ISSUES.md) and [Decision log](docs/DECISIONS.md).

## Exact next action

Evaluate optional reputation evidence with an explicit one-address consent flow. See [the next Milestone 01 tasks](NEXT_TASKS.md).
