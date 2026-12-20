# AEGIS design decisions

## Core process boundary

The passive Radar is the inventory scope for 1.0. Advance to Core with the existing observations, archive and export. Keep optional IP reputation outside the release requirement.

Run the collector and history writer in an explicitly started user process. Keep the existing desktop sampler available when the Core is inactive. A per-profile OS lock gives the history database one sampler writer. The desktop attaches through a versioned, local-only protocol, sends typed requests and reads the Core's latest sample. Switching between foreground and background creates a new sampling baseline.

Use the kernel-provided peer UID on Linux and a current-account ACL plus owner verification for the Windows named pipe. Keep bounded messages and deadlines at the IPC boundary. Stop through that same authenticated interface. The Core uses the cadence and Eco profile selected at start. The first preview leaves event rules evaluated in the window and postpones service registration, sign-in startup and unattended recovery.

## Device evidence from the local OS

Windows IP Helper and Linux iproute2 provide neighbor and route data. The Linux ARP fallback supplies IPv4 only. A complete read describes the eligible entries available in the OS table. A partial read or failure preserves prior session observations with an unknown current state. The first complete reading after a gap establishes a fresh alert baseline.

Use adapter and MAC for the session grouping key and retain IPv4 and IPv6 addresses within that group. Treat Reachable, Stale, Checking, Static and Cached as distinct OS evidence. A row outside the table remains a previous observation with unknown network availability.

Build topology from current table rows and default routes. Attach a gateway only if its interface and IP identify a single current row. The radar shows unknown and previous entries without lines linking them to the host.

## Network inventory export

Export `aegis.inventory.v1` on demand using all matching rows from the current Radar filters. Store observation timestamps in Unix milliseconds. Include the attempted table read source, coverage, sampling state and the last known addresses for the matching rows. A failed read can export earlier observations with unknown state.

The Rust boundary validates the schema, types, addresses, chronology and row limits. The filename is application-defined, and the writer uses the OS Downloads folder. No background inventory files are created.

Session memory is capped at 1,280 identity groups and 4,096 address rows. Keep observations from the latest read ahead of older cache rows. Device aliases and trust annotations retain their pre-existing local storage. Persistent device history needs a separate opt-in.

## Optional offline MAC registry

Import an [IEEE Registration Authority CSV](https://standards.ieee.org/products-programs/regauth/) through the device view. AEGIS reads the files selected by the user, discards registered mailing addresses and keeps the prefix index in memory for the session. A successful import replaces the previous set. Files with conflicting assignments are rejected.

Use the longest matching MA-L, MA-M or MA-S prefix for universally administered unicast MACs. The name describes the block registrant. Vendor branding, physical ownership and device identity can differ from the registry.

## Device archive and hostname evidence

Give the device archive its own off-by-default 1-, 7- or 30-day retention. During a sampling session, the native sampler saves at most one eligible neighbor read per minute. Group by adapter, MAC and UTC hour and record the first and last timestamps, observation count and count from partial reads. A row is evidence of an OS entry. Missing observations describe a gap in coverage. Prune expired device hours on startup and during collection. Cap storage at 12,000 hours across all devices and purge older rows first. Retention and deletion run as SQLite transactions.

The archived identity supports navigation from active Radar details. Export counts per UTC day for the retained archive without identifier columns. Live inventory JSON keeps its existing field set.

Read only the OS hosts file on a user action for a selected Radar entry. The UI shows the source, timestamp, matching aliases and any truncation. Local administrator entries can be stale. Names remain in the detail view and do not enter the archive or export.

An independent reverse lookup requires an explicit action and a recent native neighbor entry for one address on the selected interface. Use the OS resolver through `dns-lookup` and show OS evidence as such. The UI waits eight seconds. One native lookup can run at a time, including after the UI timeout while the OS call finishes. Keep results out of storage, history and exports.
