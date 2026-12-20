# Known issues and limits

| Area | Limit |
| --- | --- |
| LAN coverage | AEGIS reads entries the OS has already learned. An empty table or missing entry leaves a device's status unverified. Linux may fall back to IPv4-only ARP. Sources are capped at 1,024 neighbor rows per read. |
| Identity | Rows are grouped by adapter and MAC. Randomized MACs and adapter changes can split one physical device across groups. |
| History | Radar first and last times cover the current session. The optional device archive keeps per-hour observations separately across restarts. A gap may reflect a pause, table error, retention or capacity. An observation does not establish how long a device was connected. |
| Export | JSON includes selected IP and MAC addresses, adapter names and saved labels. Its coverage and sampling fields qualify the data. Treat the file as local network information. |
| Topology | Adapter grouping and route matches derive from OS tables. Physical layout and direct connectivity between neighbors are unknown. |
| Desktop release | Builds are private and unsigned. Windows 11 hardware and Fedora KDE Wayland field verification remain open. |
| Host names | The lookup uses the local hosts file only. A matching name is a local configuration entry and can be stale. |
| Remaining roadmap scope | Active discovery, remote port and service enumeration, reverse DNS and reputation remain open. Offline MAC attribution depends on the CSV files selected for the current session. A block registrant need not be the device manufacturer. |
