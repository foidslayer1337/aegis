# AEGIS Project Status

| Field | Status |
| --- | --- |
| Current source version | Desktop 0.14.1 candidate |
| Current milestone | 01 · Network Intelligence · IN PROGRESS |
| Last published versions | Desktop [0.14.0](https://github.com/foidslayer1337/aegis/releases/tag/v0.14.0), Android [0.1.0](https://github.com/foidslayer1337/aegis/releases/tag/companion-v0.1.0) |
| Last verified desktop build | 0.14.0, source `b2356d6d59a06c10bc2a3d2248ab31904b972013`, [Windows and Linux CI](https://github.com/foidslayer1337/aegis/actions/runs/50417528457) |

## Completed or tested

- VERIFIED in 0.13.0 · Passive IPv4/IPv6 collection from the OS, per-adapter topology, explicit aliases, offline ASN and country lookups, terminal workspace.
- VERIFIED in 0.14.0 · Session history across incomplete or failed table reads. Incomplete reads preserve earlier entries and do not establish device alerts.
- VERIFIED in 0.14.0 · Coverage and status filters, uncertainty indicators on the radar, and validated JSON serialization of the filtered inventory.

## Partial work and remaining tasks

- IN PROGRESS · First and last observations are session-scoped. The optional aggregate archive contains event counts. Longer-lived device history needs separate retention and deletion controls.
- IN PROGRESS · Device states represent OS table evidence. Reachability of absent devices stays unknown.
- TESTED for 0.14.1 in [PR #4](https://github.com/foidslayer1337/aegis/pull/4) · Offline registration lookup from user-selected MAC registry CSV files. The branch passed 46 TypeScript tests and a focused browser test. [Windows and Linux CI passed](https://github.com/foidslayer1337/aegis/actions/runs/50419471497).
- NOT STARTED · Hostname evidence, reverse DNS and optional IP reputation.
- BLOCKED · Active discovery and remote port and service enumeration. No acceptance result exists for those items. Milestone 01 remains open.

## Test results and blockers

- 43 TypeScript tests passed. Type checking and the Vite production build passed. A browser test with a controlled IPC fixture covered pagination, filtered export, dual-stack addresses, saved labels, pause and partial reads at 820 and 1,280 pixels.
- Native JSON validation and Linux parser tests passed in isolation. The live LAN test is blocked by workspace netlink permissions. Full Tauri compilation is blocked locally by missing GTK and GLib development libraries. Both platform builds passed on the [Desktop workflow](https://github.com/foidslayer1337/aegis/actions/runs/50417528457). The [publishing workflow](https://github.com/foidslayer1337/aegis/actions/runs/50419360852) rechecked installers and package digests.
- See [Known issues](KNOWN_ISSUES.md) and [Decision log](docs/DECISIONS.md).

## Exact next action

Verify the exact 0.14.1 commit on main, then package the private preview. Continue with [the next Milestone 01 tasks](NEXT_TASKS.md).
