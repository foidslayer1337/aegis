# AEGIS Project Status

| Field | Status |
| --- | --- |
| Current source version | Desktop 0.14.0 candidate |
| Current milestone | 01 · Network Intelligence · IN PROGRESS |
| Last published versions | Desktop [0.13.0](https://github.com/foidslayer1337/aegis/releases/tag/v0.13.0), Android [0.1.0](https://github.com/foidslayer1337/aegis/releases/tag/companion-v0.1.0) |
| Last verified desktop build | 0.13.0, source `ea65c0ccf787621a29d8393bcf4d31c193ce0d93`, [Windows and Linux CI](https://github.com/foidslayer1337/aegis/actions/runs/50411467695) |

## Completed or tested

- VERIFIED in 0.13.0 · Passive IPv4/IPv6 collection from the OS, per-adapter topology, explicit aliases, offline ASN and country lookups, terminal workspace.
- TESTED locally for 0.14.0 · Session history across incomplete or failed table reads. Incomplete reads preserve earlier entries and do not establish device alerts.
- TESTED locally for 0.14.0 · Coverage and status filters, uncertainty indicators on the radar, and validated JSON serialization of the filtered inventory.

## Partial work and remaining tasks

- IN PROGRESS · First and last observations are session-scoped. The optional aggregate archive contains event counts. Longer-lived device history needs separate retention and deletion controls.
- IN PROGRESS · Device states represent OS table evidence. Reachability of absent devices stays unknown.
- NOT STARTED · Hostname evidence, MAC vendor attribution, reverse DNS and optional IP reputation.
- BLOCKED · Active discovery and remote port and service enumeration. No acceptance result exists for those items. Milestone 01 remains open.

## Test results and blockers

- 43 TypeScript tests passed. Type checking and the Vite production build passed. A browser test with a controlled IPC fixture covered pagination, filtered export, dual-stack addresses, saved labels, pause and partial reads at 820 and 1,280 pixels.
- Native JSON validation and Linux parser tests passed in isolation. The live LAN test is blocked by workspace netlink permissions. Full Tauri compilation is blocked locally by missing GTK and GLib development libraries. Windows and Linux CI will verify both platform builds.
- See [Known issues](KNOWN_ISSUES.md) and [Decision log](docs/DECISIONS.md).

## Exact next action

Verify the 0.14.0 source commit on the Windows and Linux desktop workflow. Publish the private preview after both jobs pass. Resume Milestone 01 with [the first remaining implementation task](NEXT_TASKS.md).
