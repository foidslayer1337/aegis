# AEGIS design decisions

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
