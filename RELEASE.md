## AEGIS 0.8.0 · Keyboard workspace, Eco sampling and package validation

- Press **Ctrl + K** to jump to views, processes, devices and actions. Use the arrow keys to select and Enter to open. Press **/** to focus the current view's filter. Search by technical terms such as `tcp`, `dns`, `audit` or `rx`.
- The new workspace keeps sampling state and RX/TX visible at the bottom, including while browsing history. The compact view increases row density. Process and socket tables keep their headers visible while scrolling.
- Eco keeps system counters current while refreshing process and TCP inventories on a slower schedule. The System, Connections and Map views show the inventory timestamp. Retained details show that timestamp when available.
- **Ochrona / Protection** includes a read-only Secure Boot check. Missing or restricted data stays unknown.
- **Ustawienia / Settings** includes built-in help for shortcuts, reports, audit evidence and releases.
- Packaging tests exercise the Windows setup executable and launch the Linux RPM and AppImage payloads. Sustained tests compare CPU and memory across 48 native Eco readings.

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The alternative AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
