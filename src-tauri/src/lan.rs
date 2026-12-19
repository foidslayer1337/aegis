//! Read local OS caches. Never solicit a neighbor, send a packet, or look up a name.
use serde::Serialize;
use std::net::IpAddr;

const MAX_ROWS: usize = 1024;

#[derive(Clone, Debug, Serialize)]
pub struct Neighbor {
    pub ip: IpAddr,
    pub mac: String,
    pub adapter: String,
    pub state: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct Route {
    pub adapter: String,
    pub gateway: Option<IpAddr>,
    pub family: u8,
    pub metric: u32,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Lan {
    pub at: i64,
    pub source: &'static str,
    pub neighbors: Vec<Neighbor>,
    pub routes: Vec<Route>,
    pub errors: Vec<String>,
    pub limited: bool,
    pub neighbors_ok: bool,
    pub neighbors_partial: bool,
    pub routes_ok: bool,
}

impl Lan {
    fn record(&mut self, ip: IpAddr, bytes: &[u8], adapter: &str, state: &'static str) {
        if adapter.is_empty() || adapter == "lo" || bytes.len() != 6 ||
            bytes[0] & 1 != 0 || bytes.iter().all(|b| *b == 0) ||
            ip.is_multicast() || ip.is_loopback() || ip.is_unspecified() ||
            matches!(ip, IpAddr::V4(v) if v.is_broadcast()) {
            return;
        }
        if self.neighbors.len() >= MAX_ROWS {
            self.limited = true;
            return;
        }
        let mac = bytes.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(":");
        self.neighbors.push(Neighbor { ip, mac, adapter: adapter.to_owned(), state });
    }

    pub fn read() -> Self {
        let mut result = Self::default();
        platform::collect(&mut result);
        result.neighbors.sort_by(|a, b| {
            (&a.adapter, &a.mac, a.ip).cmp(&(&b.adapter, &b.mac, b.ip))
        });
        result.neighbors.dedup_by(|a, b| a.adapter == b.adapter && a.mac == b.mac && a.ip == b.ip);
        result.routes.sort_by_key(|r| (r.family, r.metric));
        result.at = crate::epoch();
        result
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use serde_json::Value;
    use std::{fs, path::Path, process::Command};

    fn ip_json(args: &[&str]) -> Result<Vec<Value>, String> {
        // Only fixed system paths and fixed arguments. No shell, PATH, or user input.
        let executable = ["/usr/sbin/ip", "/usr/bin/ip", "/sbin/ip", "/bin/ip"]
            .into_iter().find(|p| Path::new(p).is_file()).ok_or("iproute2 unavailable")?;
        let out = Command::new(executable).env_clear().env("LC_ALL", "C")
            .arg("-j").args(args).output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!("iproute2: {}", String::from_utf8_lossy(&out.stderr)
                .chars().take(180).collect::<String>().trim()));
        }
        if out.stdout.len() > 8 * 1024 * 1024 {
            return Err("OS response exceeds 8 MiB".to_owned());
        }
        serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())
    }

    fn mac(text: &str) -> Option<[u8; 6]> {
        let mut parts = text.split(':');
        let mut address = [0; 6];
        for byte in &mut address {
            let item = parts.next()?;
            if item.len() != 2 { return None; }
            *byte = u8::from_str_radix(item, 16).ok()?;
        }
        parts.next().is_none().then_some(address)
    }

    fn neighbors(lan: &mut Lan, records: Vec<Value>) {
        for row in records {
            let Some(ip) = row["dst"].as_str().and_then(|v| v.parse().ok()) else { continue };
            let Some(bytes) = row["lladdr"].as_str().and_then(mac) else { continue };
            let Some(adapter) = row["dev"].as_str() else { continue };
            let state = match row["state"][0].as_str().or_else(|| row["state"].as_str()) {
                Some("REACHABLE") => "reachable",
                Some("STALE") => "stale",
                Some("DELAY" | "PROBE") => "checking",
                Some("PERMANENT") => "static",
                Some("FAILED" | "INCOMPLETE" | "NOARP") => continue,
                _ => "cached",
            };
            lan.record(ip, &bytes, adapter, state);
        }
    }

    fn arp(lan: &mut Lan, raw: &str) {
        for line in raw.lines().skip(1) {
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields.len() < 6 { continue; }
            let flags = u32::from_str_radix(fields[2].trim_start_matches("0x"), 16).unwrap_or(0);
            if flags & 2 == 0 { continue; }
            if let (Ok(ip), Some(bytes)) = (fields[0].parse(), mac(fields[3])) {
                lan.record(ip, &bytes, fields[5], "cached");
            }
        }
    }

    pub fn collect(lan: &mut Lan) {
        lan.source = "iproute2";
        match ip_json(&["neigh", "show"]) {
            Ok(rows) => {
                neighbors(lan, rows);
                lan.neighbors_ok = true;
            }
            Err(error) => {
                lan.errors.push(format!("NDP/ARP: {error}"));
                match fs::read_to_string("/proc/net/arp") {
                    Ok(raw) => {
                        lan.source = "/proc/net/arp · IPv4";
                        arp(lan, &raw);
                        lan.neighbors_ok = true;
                        lan.neighbors_partial = true;
                    }
                    Err(e) => lan.errors.push(format!("ARP: {e}")),
                }
            }
        }
        lan.routes_ok = true;
        for (flag, family) in [("-4", 4), ("-6", 6)] {
            match ip_json(&[flag, "route", "show", "default"]) {
                Ok(rows) => for row in rows {
                    let Some(adapter) = row["dev"].as_str() else { continue };
                    if row["dst"].as_str() != Some("default") { continue; }
                    lan.routes.push(Route {
                        adapter: adapter.into(), family,
                        gateway: row["gateway"].as_str().and_then(|v| v.parse().ok()),
                        metric: row["metric"].as_u64().unwrap_or(0) as u32,
                    });
                },
                Err(e) => {
                    lan.routes_ok = false;
                    lan.errors.push(format!("IPv{family}: {e}"));
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn rejects_incomplete_and_parses_dual_stack() {
            let mut s = Lan::default();
            let rows = serde_json::json!([
                {"dev":"eth0","dst":"192.0.2.1","state":["REACHABLE"],"lladdr":"02:00:00:00:00:01"},
                {"dev":"eth0","dst":"2001:db8::1","state":["STALE"],"lladdr":"02:00:00:00:00:01"},
                {"dev":"eth0","dst":"192.0.2.2","state":["FAILED"],"lladdr":"02:00:00:00:00:02"},
                {"dev":"eth0","dst":"192.0.2.3","state":["INCOMPLETE"]}]);
            neighbors(&mut s, serde_json::from_value(rows).unwrap());
            assert_eq!(s.neighbors.len(), 2);
            assert_eq!(s.neighbors[0].state, "reachable");
            assert!(s.neighbors[1].ip.is_ipv6());
            assert!(mac("02:00:00:00:00:zz").is_none());
        }
        #[test]
        fn fallback_checks_complete_flag() {
            let mut s = Lan::default();
            arp(&mut s, "header\n192.0.2.1 0x1 0x2 02:00:00:00:00:01 * eth0\n192.0.2.2 0x1 0x0 02:00:00:00:00:02 * eth0");
            assert_eq!(s.neighbors.len(), 1);
            assert_eq!(s.neighbors[0].state, "cached");
        }
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::net::{Ipv4Addr, Ipv6Addr};
    use windows_sys::Win32::NetworkManagement::{IpHelper::*, Ndis::NET_LUID_LH};
    use windows_sys::Win32::Networking::WinSock::{SOCKADDR_INET, AF_UNSPEC, AF_INET, AF_INET6};

    struct Table<T>(*mut T);
    impl<T> Drop for Table<T> {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // Both tables are owned by IP Helper and returned via the same release function.
                unsafe { FreeMibTable(self.0.cast()); }
            }
        }
    }

    fn address(addr: &SOCKADDR_INET) -> Option<IpAddr> {
        // Inspect the family before accessing the corresponding union member.
        unsafe {
            match addr.si_family {
                AF_INET => Some(Ipv4Addr::from(addr.Ipv4.sin_addr.S_un.S_addr.to_ne_bytes()).into()),
                AF_INET6 => Some(Ipv6Addr::from(addr.Ipv6.sin6_addr.u.Byte).into()),
                _ => None,
            }
        }
    }

    fn name(luid: &NET_LUID_LH, index: u32) -> String {
        let mut alias = [0u16; 257];
        if unsafe { ConvertInterfaceLuidToAlias(luid, alias.as_mut_ptr(), alias.len()) } == 0 {
            let n = alias.iter().position(|v| *v == 0).unwrap_or(alias.len());
            return String::from_utf16_lossy(&alias[..n]);
        }
        format!("if#{index}")
    }

    pub fn collect(lan: &mut Lan) {
        lan.source = "Windows IP Helper";
        let mut table = Table::<MIB_IPNET_TABLE2>(std::ptr::null_mut());
        let status = unsafe { GetIpNetTable2(AF_UNSPEC, &mut table.0) };
        if status == 232 { // ERROR_NO_DATA
            lan.neighbors_ok = true;
        } else if status != 0 || table.0.is_null() {
            lan.errors.push(format!("GetIpNetTable2: {status}"));
        } else {
            lan.neighbors_ok = true;
            // Windows allocates a documented variable-length array after NumEntries.
            let rows = unsafe {
                std::slice::from_raw_parts(std::ptr::addr_of!((*table.0).Table).cast::<MIB_IPNET_ROW2>(),
                    (*table.0).NumEntries as usize)
            };
            for row in rows {
                if row.PhysicalAddressLength != 6 { continue; }
                let state = match row.State {
                    2 | 3 => "checking",
                    4 => "stale",
                    5 => "reachable",
                    6 => "static",
                    _ => continue,
                };
                if let Some(ip) = address(&row.Address) {
                    lan.record(ip, &row.PhysicalAddress[..6], &name(&row.InterfaceLuid, row.InterfaceIndex), state);
                }
            }
        }
        let mut routes = Table::<MIB_IPFORWARD_TABLE2>(std::ptr::null_mut());
        let status = unsafe { GetIpForwardTable2(AF_UNSPEC, &mut routes.0) };
        if status == 232 {
            lan.routes_ok = true;
        } else if status != 0 || routes.0.is_null() {
            lan.errors.push(format!("GetIpForwardTable2: {status}"));
        } else {
            lan.routes_ok = true;
            let rows = unsafe {
                std::slice::from_raw_parts(std::ptr::addr_of!((*routes.0).Table).cast::<MIB_IPFORWARD_ROW2>(),
                    (*routes.0).NumEntries as usize)
            };
            for row in rows {
                if row.DestinationPrefix.PrefixLength != 0 { continue; }
                let Some(ip) = address(&row.NextHop) else { continue };
                lan.routes.push(Route {
                    adapter: name(&row.InterfaceLuid, row.InterfaceIndex),
                    family: if ip.is_ipv4() { 4 } else { 6 },
                    gateway: (!ip.is_unspecified()).then_some(ip),
                    metric: row.Metric,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_unicast_pairs_are_visible() {
        let mut s = Lan::default();
        let ip = "192.0.2.7".parse().unwrap();
        s.record(ip, &[0;6], "x", "cached");
        s.record(ip, &[1,0,0,0,0,1], "x", "cached");
        s.record("ff02::1".parse().unwrap(), &[2,0,0,0,0,1], "x", "cached");
        assert!(s.neighbors.is_empty());
        s.record(ip, &[2,0,0,0,0,1], "x", "cached");
        assert_eq!(s.neighbors[0].mac, "02:00:00:00:00:01");
    }
    #[test]
    fn reads_os_tables_without_requiring_any_neighbor() {
        let lan = Lan::read();
        assert!(lan.at > 0);
        assert!(lan.neighbors_ok && lan.routes_ok, "{:?}", lan.errors);
        assert!(lan.neighbors.len() <= MAX_ROWS);
        assert!(lan.neighbors.iter().all(|n| !n.ip.is_multicast() && !n.ip.is_loopback()));
    }
}
