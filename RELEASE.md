## AEGIS 0.13.0 · Terminal workspace

- The desktop uses a terminal-style workspace with compact navigation, a continuous telemetry strip and a prominent command bar.
- Press **Ctrl + K** and type `ip 1.1.1.1` for an offline lookup or `conn pid:1234` to open a socket filter.
- **Sprawdź IP / IP Intelligence** shows the matched IPtoASN range. Open matching socket rows directly from the result.

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The alternative AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
