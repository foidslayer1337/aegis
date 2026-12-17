# Local checks and DNS coverage

Run **Ochrona → Sprawdź teraz** to read current settings. The six checks are platform-specific, equal in weight, and separate from connection counts. The gauge shows how many stated criteria were met out of five. Verified includes met and review results. Unknown includes missing data and ambiguous states. Unknown does not add a point or count as a failed check. The checks are a short configuration review. They cannot establish that the computer is free of malware.

## Windows

| Check | Source and criterion | Limits |
| --- | --- | --- |
| Standard privileges | Current Windows principal does not have the active Administrator role | The check refers to the current process context |
| Firewall · domain | Enabled flag for the domain profile | May be inactive on this network |
| Firewall · private | Enabled flag for the private profile | Does not evaluate individual policies |
| Firewall · public | Enabled flag for the public profile | Does not evaluate other vendors |
| Defender | Real-time protection enabled when Defender reports Normal mode | Other modes, missing modules and unsupported configurations stay unknown |

Firewall values come from the active policy store. Compare them with Windows Security and your system administrator's policy. A review result can have a legitimate explanation. AEGIS never modifies these settings.

[Windows Firewall profiles](https://learn.microsoft.com/en-us/powershell/module/netsecurity/get-netfirewallprofile) · [Microsoft Defender status](https://learn.microsoft.com/en-us/powershell/module/defender/get-mpcomputerstatus)

## Linux

| Check | Criterion | Source |
| --- | --- | --- |
| Standard privileges | Effective user ID differs from zero | `/proc/self/status` |
| ASLR | Full randomization, value 2 | `/proc/sys/kernel/randomize_va_space` |
| Symbolic link protection | Value 1 | `/proc/sys/fs/protected_symlinks` |
| Hard link protection | Value 1 | `/proc/sys/fs/protected_hardlinks` |
| SELinux | Enforcing, value 1 | `/sys/fs/selinux/enforce` |

An unavailable SELinux source is unverified. A system using a different security framework may have no such file. Linux kernel checks do not measure antivirus or firewall coverage. Comparing scores across platforms is misleading.

[Kernel settings](https://docs.kernel.org/admin-guide/sysctl/kernel.html) · [Filesystem settings](https://docs.kernel.org/admin-guide/sysctl/fs.html)

## DNS visibility

Use **Diagnostyka → Odczytaj DNS** for an explicit local read. Windows returns configured server addresses per interface, including interfaces that may currently be inactive. Linux parses nameserver addresses in the resolver configuration. For the standard systemd stub addresses, it also attempts to read the systemd resolver file. The additional list is only a hint about possible upstream servers. Per-link selection, resolver priorities, custom browser settings, VPNs and encrypted DNS can lead to different behavior.

A second complete reading compares addresses by source without considering order. Partial readings disable comparison until a second complete pair is available. The feature does not issue DNS queries, inspect domains, verify server reachability or determine whether DNS traffic is encrypted. Clear the readings with the bin icon.

[Windows resolver addresses](https://learn.microsoft.com/en-us/powershell/module/dnsclient/get-dnsclientserveraddress) · [Linux resolver file](https://man7.org/linux/man-pages/man5/resolver.5.html) · [systemd-resolved](https://www.freedesktop.org/software/systemd/man/latest/systemd-resolved.service.html)

## Secure Boot

On Windows the check reads `UEFISecureBootEnabled` from the state key documented by [Microsoft](https://support.microsoft.com/en-us/servicing/os/windows/2025/11/sample-secure-boot-inventory-data-collection-script). On Linux it reads the standard UEFI SecureBoot variable from efivarfs, skips four [attribute bytes](https://docs.kernel.org/filesystems/efivarfs.html) and accepts the one-byte state. Restricted, missing and malformed data stay unknown. This check is a local configuration read. It never writes EFI variables or requests administrator access.
