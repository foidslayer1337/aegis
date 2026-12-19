# Known issues and limits

| Area | Limit |
| --- | --- |
| LAN coverage | AEGIS reads entries the OS has already learned. An empty table or missing entry leaves a device's status unverified. Linux may fall back to IPv4-only ARP. Sources are capped at 1,024 neighbor rows per read. |
| Identity | Rows are grouped by adapter and MAC. Randomized MACs and adapter changes can split one physical device across groups. |
| History | First and last times represent OS table observations during the current app session. Older entries expire after eight hours on successful reads and can roll out sooner under memory limits. If the wall clock moves backwards, observation history starts a new baseline. |
| Export | JSON includes selected IP and MAC addresses, adapter names and saved labels. Its coverage and sampling fields qualify the data. Treat the file as local network information. |
| Topology | Adapter grouping and route matches derive from OS tables. Physical layout and direct connectivity between neighbors are unknown. |
| Desktop release | Builds are private and unsigned. Windows 11 hardware and Fedora KDE Wayland field verification remain open. |
| Remaining roadmap scope | Active discovery, remote port and service enumeration, host naming, reverse DNS and reputation remain open. Offline MAC attribution depends on the CSV files selected for the current session. A block registrant need not be the device manufacturer. |
