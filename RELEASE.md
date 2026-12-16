## AEGIS 0.7.0 · Local analyst, audit export and settings backup

- **Analityk / Analyst** explains selected observations using a local Ollama GGUF model. List installed models, choose a topic, preview the exact numeric context and confirm sending. Use Ollama's local-only mode. Model output is displayed as plain text.
- **Ochrona / Protection** can export a completed audit to PDF, CSV or JSON. Each row keeps the source and distinguishes missing observations from values that need review.
- **Ustawienia / Settings** can export and restore appearance, sampling and alert preferences from a validated JSON file. The preview shows key settings before changes are applied.

The chart and audit use local observations. Intermittent connections and other changes between readings can be missed. Model output requires human review.

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The alternative AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
