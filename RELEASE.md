## AEGIS 0.5.0 · Reports and history

- **Raporty / Reports** offers day, seven-day and 30-day windows with local calendar boundaries, including daylight saving changes. Choose a bar or table row to inspect the corresponding saved samples.
- **Historia / History** can display one selected hour. Aggregate storage stays off by default. Choose a retention period in Settings to begin.
- Download and upload byte totals use observed adapter counter changes through the last save. Missed intervals, paused sampling and unavailable counters are not estimated. Older samples have no byte totals. A VPN can cause overlap between adapters.
- Export an English one-page PDF, JSON or CSV to Downloads. Reports contain aggregate statistics only. Clearing history also clears saved volumes.

- New optional **Minute details** storage keeps selected process, remote TCP endpoint and neighbor observations for up to 24 hours. It is off by default. Enable it separately in Settings after choosing aggregate retention. Select a timestamp in History to inspect saved details. You can delete these details independently. They are never included in the aggregate exports.

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The alternative AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
