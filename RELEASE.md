## AEGIS 0.4.0 · Alerts and power profiles

- **Settings → Desktop notifications** lets you opt into generic local messages, choose categories, exclude trusted devices, mute for an hour or set quiet hours. System messages contain no addresses, device names, PIDs or measurements. The manual test ignores quiet hours.
- **Alert thresholds** can log sustained CPU, RAM, download and upload readings. Limits are disabled by default. Three consecutive qualifying samples trigger one entry, with a lower reset threshold.
- **Events** now supports search, review filters, evidence and suggested follow-up. The overview includes the most recent event and coverage from the last manual protection check.
- Both platforms accept `--eco` for one launch. CI opens the native application in both configurations.

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The alternative AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
