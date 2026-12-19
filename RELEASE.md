## AEGIS 0.14.0 · Passive network inventory

- **Urządzenia / Devices** distinguishes OS-reported reachability, cached entries and earlier session observations.
- **Eksport JSON / Export JSON** writes all matching rows to Downloads with addresses, labels, observation times and reading coverage.
- A partial neighbor read keeps earlier entries in **Cała sesja / All session**. The topology shows routes and current table rows.

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The alternative AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
