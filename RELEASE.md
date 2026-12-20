## AEGIS 0.14.2 · Device archive and local host names

- Open **Urządzenia → Archiwum urządzeń / Devices → Device archive** to opt into 1-, 7- or 30-day storage for OS neighbor observations. Search by MAC or adapter and inspect the first and last retained entries.
- **Podsumowanie CSV / Summary CSV** exports daily counts without device identifiers. Clearing or turning off the archive removes its stored observations.
- **Sprawdź plik hosts / Check hosts file** reads configured names for the selected device from the system hosts file on request.

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The alternative AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
