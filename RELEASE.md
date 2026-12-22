## AEGIS 0.16.0 · Linux application TCP preview

- Open **Ruch aplikacji / Application traffic** for observed TCP download and upload per process and a chart covering up to 15 minutes in window memory.
- Linux uses kernel TCP payload counters. The result includes loopback. Windows and UDP byte measurement remain pending.

- Use **Ustawienia / Settings → Uruchamiaj po zalogowaniu / Start at login** to enable OS supervision for the current account. AEGIS also starts Core immediately.
- Windows uses Task Scheduler and a lightweight AEGIS launcher. Linux uses the systemd user manager. Both retry after an unexpected Core exit. Reopening the window reconnects to Core.
- **Wyłącz autostart i zatrzymaj / Disable login startup and stop** shuts down Core and removes its startup registration. Use it before moving an executable or uninstalling. AEGIS preserves history and settings.
- Background sampling uses the current retention settings. Desktop alert rules require an open window.
- Enable **System tray icon** and **Keep window on close** to route × to the tray on Windows or minimize the window on Linux.

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
