# Next tasks

1. Run the login, crash recovery and removal tests in Windows and Linux user sessions. Verify **Resume Core** uses the saved registration and package 0.15.1 after both platforms pass.
2. Verify close-to-tray or close-to-minimize, restore, desktop quit and Core stop on Windows 11 and Fedora KDE Wayland.
3. Run the Linux application traffic probe where `NETLINK_SOCK_DIAG` is available. Verify IPv6 and measure collection overhead before expanding measurement coverage.
4. Evaluate a Windows ETW provider for measured bytes, process identities, event loss handling and minimal privileges.
