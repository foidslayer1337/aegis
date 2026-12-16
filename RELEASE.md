## AEGIS 0.3.0 · Protection and DNS diagnostics

- **Ochrona / Protection** checks five OS settings on demand. Each result shows its source, expected state and coverage. Missing readings stay unverified. No system configuration changes.
- **Diagnostyka / Diagnostics** reads configured DNS server addresses only when requested. Refresh to compare two readings. No DNS requests, domain history or traffic inspection.
- **Ustawienia / Settings** adds an optional system tray menu and Eco mode. On Windows, use the tray menu to hide and reopen the window. Linux keeps it in the task switcher when minimized. Closing the window still exits.
- Hidden windows request updates every 20 seconds. Eco mode uses at least five seconds between updates and removes mini charts. Identical session changes less than a minute apart are grouped.

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The alternative AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
