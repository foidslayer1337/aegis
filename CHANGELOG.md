# Changelog

## 0.16.0 · Linux application TCP preview

- Added a Linux socket counter provider with IPv4/IPv6 support, stable socket and process identity checks, and explicit coverage.
- Added Application traffic with per-process RX and TX, a searchable ranking, in-memory charts, and readings without a known owner.
- Added a loopback probe for controlled bidirectional payload totals and tests for truncation, PID reuse and duplicate samples.

## 0.15.1 · User-managed Core startup

- Added opt-in Core startup through Windows Task Scheduler and the Linux systemd user manager.
- Configured bounded restart on failure and preserved one database owner while the OS restarts Core.
- Added **Resume Core** for a configured supervisor whose sampler is unreachable. The action reuses the saved profile and begins a fresh recovery attempt.
- Added an opt-in close-to-tray preference with Linux minimization and an explicit desktop quit action.
- Added explicit removal of startup registration and the running Core while preserving the database and settings.

## 0.15.0 · 2026-12-20 · Background Core preview

- Added an opt-in user process that continues collecting measurements and writing eligible history after the desktop window closes.
- Added same-account local IPC, exclusive sampler ownership of SQLite, desktop reattachment and controlled stop.
- Distinguished pausing the display in background mode from pausing sampling in window mode.
- Defined the passive Radar scope for 1.0.

## 0.14.3 · 2026-12-20 · On-demand reverse lookup

- Added a user-initiated name lookup via the OS resolver for one selected address from the latest native neighbor table.
- Separated missing names, temporary failure and timeout, with results scoped to the current detail view.

## 0.14.2 · 2026-12-20 · Device archive and local host names

- Added an opt-in device archive with first and last observations, per-device hourly timelines, and 1-, 7- and 30-day retention.
- Added archive search, a shortcut from Radar details, explicit deletion and a CSV of UTC daily counts without device identifiers.
- Added an on-demand lookup of names from the system hosts file for a selected Radar entry. Results show the source and stay in the detail view.

## 0.14.1 · 2026-12-19 · Offline MAC registry preview

- Added local import of IEEE MA-L, MA-M and MA-S CSV files for the current desktop session.
- Displayed the block registrant and longest matching prefix for globally administered unicast entries.

## 0.14.0 · 2026-12-19 · Passive network inventory preview

- Added JSON export for all filtered device rows, including IPv4 and IPv6 addresses, local labels, trust annotations, first and last observations, and coverage.
- Preserved earlier session observations across partial neighbor reads and distinguished IPv4-only fallback from a full table.
- Added OS reachability and cache filters, date-aware device details, and distinct radar markers for earlier observations.

## 0.13.0 · 2026-12-19 · Terminal workspace and ASN ranges

- Restyled the workspace with compact terminal typography, a continuous telemetry strip and a command-first toolbar.
- Added `ip ADDRESS` and `conn FILTER` shortcuts in the command palette.
- Displayed the matching IPtoASN range and linked address results to filtered Connections. Exact-IP filters match compressed IPv6 and mapped IPv4 equivalents.

## 0.12.0 · 2026-12-18 · TCP observation time

- Added observation time for established TCP rows in Connections.
- Measured fresh socket inventories with the native monotonic clock and reset the measurement across sampling gaps, restarts and partial TCP reports.

## 0.11.0 · 2026-12-18 · IP Intelligence preview

- Added offline IPv4 and IPv6 lookup by address or endpoint, with network scope, country, ASN and organization.
- Added shortcuts from the live Connections table and Connection Map. Bundled lookups remain available while monitoring is paused.

## 0.10.0 · 2026-12-17 · Compare reporting periods

- Added comparison for adjacent 1, 7 and 30-day local calendar windows.
- Added per-window sample counts and measured transfer durations, raw traffic totals, rates per observed hour, mean resource usage and observed peak TCP count.
- Added a combined aggregate CSV with window labels. Single-period exports keep their existing formats.
- Preserved missing observations and calendar boundaries across time changes.

## 0.9.0 · 2026-12-17 · Local event archive

- Added optional minute and category counts to the local history database.
- Added daily browsing, review and category filters, CSV export and links to the hour of recorded measurements.
- Added a correlated archive in the History view. Session details, device identifiers, IPs, PIDs and process names are excluded from archived counts.
- Added a comparison of consecutive audits with separate coverage and value changes.
- Added separate consent and deletion, retention checks, duplicate-batch handling and archive failure feedback.

## 0.8.0 · 2026-12-17 · Keyboard workspace, Eco and installation checks

- Added a keyboard palette with actions, aliases, arrow navigation and local filter focus.
- Added a persistent live status bar, a saved compact view and sticky table headers.
- Added timestamps for the slower process and TCP inventory in Eco.
- Added the read-only Secure Boot check, built-in help and sustained tests of Windows setup and extracted Linux packages.

## 0.7.0 · 2026-12-17 · Local analyst, audit documents and settings backup

- Added on-demand Ollama integration with a numeric preview, known topics, installed local model filtering and bounded responses.
- Added local audit export with sources and separate unknown outcomes in PDF, JSON and CSV.
- Added versioned preference backups that preserve history policy, device labels and retained observations.

## 0.6.0 · 2026-12-17 · Offline map, adapter topology and console styling

- Added local IP country lookup for live and retained TCP data, with country, address family and process filters.
- Added an adapter tree for current routes and cached neighbors. Ambiguous gateways stay unlinked.
- Updated the desktop with monospace headings and readings, compact panels and stronger active navigation.

## 0.5.0 · 2026-12-16 · Calendar reports and activity history

- Added 1, 7 and 30-day aggregate reports, measured byte increments and hour navigation.
- Added local PDF, JSON and CSV export with independent format checks.
- Added optional 24-hour snapshots of TCP peers and cached devices, with separate consent, size display and deletion.
- Handled repeated local hours, missing counters and long pauses without estimating transfer.

## 0.4.0 · 2026-12-16 · Alerts and power profiles

- Added opt-in local notifications, category selection, quiet hours, snooze, exclusion of trusted devices and a manual test.
- Added CPU, memory and traffic thresholds with sustained-reading requirements and rearming.
- Added event search, review guidance, overview shortcuts and temporary `--eco` launches.
- Extended CI to measure both power profiles in the native application.

## 0.3.0 · 2026-12-16 · Protection and diagnostics

- Added on-demand checks with explicit coverage, source values and review suggestions for Windows and Linux.
- Added opt-in DNS configuration comparison without DNS requests or domain history. Raw readings stay out of SQLite and CSV.
- Added grouped event counts, a tray menu, Eco mode and hidden-window scheduling with a resume refresh.
- Extended automated coverage for real local configuration, the tray lifecycle, user-initiated checks and ten views.

## 0.2.0 · 2026-12-16 · Local network preview

- Added a paginated, passive IPv4/IPv6 radar, device details, local aliases and trust labels.
- Added configuration diagnostics for adapter addresses and default routes.
- Added the in-memory event feed and unread counter for new or returning neighbor entries, gateway changes and newly observed wildcard TCP listeners.
- Added exact IP and local endpoint filtering, device search and dashboard shortcuts.
- Extended native, frontend and browser tests. Retained the existing SQLite schema. No active discovery, privileged service, firewall changes or packet inspection.

## 0.1.0 · 2026-12-16 · Desktop preview

### Added

- Tauri 2 desktop shell and a Polish/English React interface with keyboard navigation, global search, two accents and a reduced-motion option.
- CPU, memory, process, storage and supported GPU and temperature metrics.
- Live per-adapter rates with selectable time ranges, pause and numeric CSV export.
- TCP and UDP socket tables, PID matching and application ranking by established TCP sessions.
- Optional local SQLite sample history with 1, 7 or 30 day retention and confirmation before shortening the period.
- Native collector tests, frontend tests, application launch checks and packaging jobs for Windows and Linux.

### Scope

First engineering preview. There is no active device scan, packet capture, DNS logging, security score, firewall management, background service or updater. Installer signing and distribution-specific acceptance testing remain open.
