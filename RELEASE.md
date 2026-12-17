## AEGIS 0.10.0 · Compare reporting periods

- **Raporty / Reports → Porównaj z poprzednim / Compare with preceding** compares the selected period with the immediately preceding 1, 7 or 30 local calendar days.
- View received and sent bytes, traffic per observed hour, mean CPU/RAM/GPU and observed peak TCP count for each period. Sample counts and coverage are shown separately. Missing measurements stay blank and do not produce a difference.
- **CSV obu okresów / CSV for both periods** exports aggregate rows for both windows. The first column identifies `current` or `previous`. Single-period PDF, CSV and JSON exports continue to use the selected period.
- AEGIS uses the data already saved locally. Short retention or monitoring gaps can leave the preceding period empty.

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The alternative AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
