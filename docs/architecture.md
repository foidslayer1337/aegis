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
