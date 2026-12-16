## AEGIS 0.2.0 · Devices, diagnostics and session events

- **Devices** shows IPv4 and IPv6 neighbors already in the OS cache. Select a node, add a local name and trust label, or open matching connections. Radar positions are illustrative.
- **Diagnostics** lists adapters, addresses and default routes with troubleshooting tips. No active probes or internet availability claims.
- **Events** records up to 100 changes in memory including new or returning neighbor entries, gateway changes and newly observed wildcard TCP listeners.
- Only saved labels persist with their adapter name, MAC and trust flag. They never change the firewall. Use **Urządzenia → Wyczyść oznaczenia** to remove them.

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The alternative AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
