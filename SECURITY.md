# Security and privacy

AEGIS runs as the signed-in user. It requests no capture driver, elevated debug rights, kernel module, firewall permission or remote API key. The monitoring code reads local data. It does not probe other hosts. The app has no background server in a production build.

## Data lifecycle

### Background Core

Starting the Core is explicit. Linux uses a local Unix socket with a peer UID check at both ends. Windows uses a local-only named pipe with an ACL for the current user SID and a client check of the pipe owner. The protocol is versioned, bounded and exposes typed sampler operations. The desktop and Core must obtain the same OS file lock before opening the history store for writes. The background process runs under the signed-in account.

| Data | Location | Lifetime |
| --- | --- | --- |
| Process list, addresses, socket states | Application memory | Current sample and UI selection |
| Neighbor and route details | Application memory | Current table and earlier observations for up to eight hours from the latest observation on successful updates |
| Session events including addresses, process names or PIDs | Application memory | Last 100 changes, cleared on exit |
| Explicitly saved device labels | Local webview storage under `aegis.labels.v1` | Adapter name, MAC, optional alias and trust flag until forgotten or cleared |
| Aggregate rates and per-adapter live chart | Application memory | Up to 15 minutes or 460 ticks, reset on resume |
| Language, interval, accent, motion, tray and Eco preferences | Local webview storage | Until reset with the application profile |
| Alert thresholds, categories, quiet schedule, snooze time and notification preference | Local webview storage | Until changed or the profile is cleared |
| Manual protection and DNS results | Application memory | Up to two readings per panel until cleared, a failed refresh or exit |
| Retention preference and optional aggregate points | Local SQLite file | History off by default, otherwise 1, 7 or 30 days |
| Optional process names, PID, remote IP and port, adapter, device MACs and IPs | Local SQLite file after separate confirmation | At most 24 hours of minute snapshots, up to 24 KiB per snapshot |
| Aggregate CSV, PDF and JSON | System Downloads folder | User-managed |
| Device inventory JSON | System Downloads folder | User-managed export containing addresses, adapter, labels and observation metadata |
| Imported MAC registration prefixes and organization names | Application memory | Current app session or until cleared or replaced |
| Device archive MACs, adapters and hourly observation times and counts | Local SQLite tables, off by default | Separate 1-, 7- or 30-day choice and at most 12,000 device-hour rows. Turning off or clearing the device archive deletes the rows. |
| Names for selected device addresses from the system hosts file | Application memory | Current device detail view after an explicit read |
| UTC daily totals from the device archive | System Downloads folder | User-managed CSV with counts only |

The SQLite database is `metrics.sqlite3` below the app-local data directory for `io.github.foidslayer1337.aegis`. The usual parent is `%LOCALAPPDATA%` on Windows and `$XDG_DATA_HOME` or `~/.local/share` on Linux. An empty schema can exist even with history disabled. The database is not separately encrypted. Protect the user profile and exported files. Retention runs at startup, on configuration and during sampled writes. No job runs while the app is closed. Turning off history clears stored samples after confirmation. Filesystem snapshots or backups can retain copies.

Device names and trust labels are optional and stored separately from SQLite in the local webview profile. They can identify people or devices. To remove an individual label, select **Urządzenia → Zapomnij**. To clear all saved labels, use **Wyczyść oznaczenia** and confirm. Clearing labels does not remove live OS entries or the current session log. Closing AEGIS ends the session. Trust labels cannot establish identity or alter firewall policy.

Device inventory exports contain the IP and MAC addresses, adapter names, local labels and trust annotations of the matching rows. The export is written only on request to a new app-named file in Downloads. The app records table coverage and sampling state with the data. Treat these files as local network information.

The device archive is separate from aggregate metrics history, optional minute details and event counts. Repeat readings of one cached table cannot create new observations. The archive omits IP addresses, names and trust labels. A hosts-file query returns matching names only for the requested address set. It uses a fixed system path and does not send queries to a resolver.

The separate reverse lookup sends one selected address to the OS resolver only after an explicit click. The native sampler must have a recent matching cache entry on the selected interface. The configured resolver can receive the query. AEGIS retains no history of requests or results. One OS call may remain active after the UI timeout and block another lookup until it returns.

## Boundaries

- The bundled main webview has no shell, arbitrary filesystem or network plugin grants. The production CSP limits resource loading. IPC supports snapshot retrieval, history operations, numeric CSV export, bounded aggregate reports and minute details, two fixed read-only host queries, startup Eco selection, a tray toggle, fixed local notices and the CI render signal.
- The system notification command accepts only two booleans for language and test mode. Messages contain no event details. The OS may keep notification history. The delivery path uses a fixed D-Bus service on Linux or a temporary Windows notification-area icon. It cannot deliver arbitrary text or contact a remote server.
- On Windows, host checks use the system Windows PowerShell executable with fixed query text, no profiles, restricted module path and a 12-second child timeout. The UI cannot submit a command, file path, address or domain. On Linux the new checks read bounded data from fixed paths. Neither panel modifies a firewall, elevates privileges or requests a DNS lookup.
- Adapter and process names are rendered as text. Legacy CSV accepts up to 1,500 numeric samples. Reports accept up to 31 contiguous time bins and a format identifier. The native process queries aggregates without reading the sensitive detail table. It creates a new file under Downloads and cannot accept a path from the UI.
- Linux runs iproute2 from fixed system locations with constant arguments. Neither addresses nor labels enter a command line. The fallback reads the IPv4 ARP table. The radar and diagnostic views send no discovery traffic.
- The sampler uses one native worker and a bounded request queue. Windows IP Helper and PDH accesses require unsafe bindings. Review buffer sizing, changing table sizes, counter status and handle lifetime on every binding update.
- The smoke-test flag only asks the program to exit after rendering samples. Keep it unset for normal operation.
- The local measurement fixtures `measured.json`, `checks.local.json`, `activity.local.json` and `report.local.*` can include endpoint addresses, configured resolvers, adapter names and system settings. Keep them private. CI uses ephemeral runner samples and uploads only the selected distribution files.
- If reporting a bug, include the version, OS, steps and the error text with identifying data removed. Do not attach raw socket exports, full activity logs or credentials. Use the private repository's security channel if available.

Before a stable release, review the dependency graph and bundled notices, sign distributables, validate the update path and run acceptance tests on physical machines.

## Offline country mapping

The map uses a build-time DB-IP Lite index and a bundled Natural Earth projection. Runtime classification checks only literal socket endpoints. It never queries DNS, makes internet requests, or matches an address against a threat feed. Unknown and local scopes remain explicit. Opening a retained minute reads the same data already available in its local detail view. The runner's private fixture `countries.local.json` is excluded from distribution.

## Opt-in analysis and configuration files

The Analyst connects to `http://127.0.0.1:11434` only after a click. It requests installed models and submits numerical counts for a fixed topic. It filters model names, requires locally listed GGUF entries, bypasses proxies, rejects redirects and limits response size and request time. Ollama configuration and model provenance remain the user's responsibility. Enable Ollama local-only mode. Returned text is displayed as text, with no tool execution or settings changes.

Audit exports include timestamps, local check IDs, source descriptions and results. The native app writes files to Downloads on request. The JSON settings backup contains visual, polling and alert preferences. It excludes labels, endpoints, credentials, history and retention policy. The chosen file is validated and key settings are shown before application.

Paletted actions are application-defined. Search is local, with no arbitrary commands or shell hooks. The layout preference is stored under its own local key. It is independent of the settings backup or collection policy.

## Archive of observations

Archive requires existing history retention and independent consent from the Events screen. It is disabled on upgrade. The database stores a minute timestamp, event category code, count and the timestamp of the last accepted batch for deduplication. No local or remote endpoint identifiers, process names, detail text or labels enter the archive. CSV includes minute timestamps, category keys and counts. Turning off archival clears only the archive. Turning off history clears all saved data governed by history retention. Older versions do not maintain the archive schema while they are installed.

Both comparison windows read the same local aggregate history used by the single-period report. The joint CSV contains window labels, interval timestamps and aggregate metrics. It excludes archive event rows, addresses, device labels and the optional per-minute process detail. The report uses an application-defined file name in Downloads. Exported CSVs are managed separately from history retention.
