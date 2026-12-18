## AEGIS 0.12.0 · TCP observation time

- Open **Połączenia / Connections** and check **Czas obserwacji / Observed for** on an established TCP row.
- AEGIS measures the time between the first and latest matching observations. Resuming the monitor, a partial TCP read or a long gap starts a new measurement. Eco retains the latest duration until the next socket inventory.
- A reconnect between samples can go undetected when the observable socket identity is reused. Observation times stay in the live view during the current session.

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The alternative AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
