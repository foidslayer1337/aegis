## AEGIS 0.9.0 · Local event archive

- **Zdarzenia / Events → Archiwum / Archive** stores observation counts by minute and category after you opt in. It follows the existing 1, 7 or 30-day local history retention. Enable local history first.
- Filter an archived day by category or review status, jump from an event minute to the measurements for that hour, or export the whole selected day to CSV. **Historia / History** shows archived events within the currently selected date and hour.
- Only counts, category codes and timestamps are stored. IPs, MACs, PIDs and process names remain separate. Turning off the event archive clears its entries. Turning off history clears all saved measurements and the event archive.
- Counts reflect observations while AEGIS runs. A period with no saved entries can also indicate a paused or closed application. Archive remains disabled on upgrade.

- **Ochrona / Protection** compares the last two completed audits in the current window. It shows when a setting changed or could no longer be read and calls out changed sources separately.

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The alternative AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
