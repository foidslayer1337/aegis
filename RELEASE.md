## AEGIS 0.14.3 · On-demand reverse lookup

- Open **Reverse lookup** in a Radar device's details, select an address and choose **Zapytaj resolver / Query resolver**.
- AEGIS checks for a recent native neighbor entry on the same adapter. The OS may use the configured resolver or answer from local sources.
- The result shows a returned name, missing name, failure or timeout. Requests and results stay out of device history and exports.

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The alternative AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
