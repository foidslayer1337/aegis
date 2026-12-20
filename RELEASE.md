## AEGIS 0.15.0 · Background Core preview

- In **Ustawienia / Settings**, choose **Uruchom w tle / Start in background**. The user process keeps sampling after the window closes and follows existing history retention and consent.
- Reopening the desktop attaches to the running sampler. **Zatrzymaj proces w tle / Stop background process** shuts it down and returns the open app to window mode.
- While Core runs, the toolbar pauses the display. Rules evaluated in the window require an open window.

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The alternative AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
