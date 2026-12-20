use serde::Serialize;
use std::{collections::BTreeMap, fs::File, io::Read, net::IpAddr, path::PathBuf};

const MAX_FILE_BYTES: u64 = 1024 * 1024;
const MAX_ADDRESSES: usize = 1024;
const MAX_NAMES: usize = 8;

#[derive(Serialize)]
pub struct HostNames {
    at: i64,
    source: &'static str,
    partial: bool,
    entries: BTreeMap<IpAddr, Vec<String>>,
}

pub(crate) fn valid_name(name: &str) -> bool {
    let name = name.strip_suffix('.').unwrap_or(name);
    !name.is_empty() && name.len() <= 253 && name.split('.').all(|label| {
        let bytes = label.as_bytes();
        (1..=63).contains(&bytes.len()) &&
            bytes.first().is_some_and(u8::is_ascii_alphanumeric) &&
            bytes.last().is_some_and(u8::is_ascii_alphanumeric) &&
            bytes.iter().all(|byte| byte.is_ascii_alphanumeric() || *byte == b'-')
    })
}

fn find_names(text: &str, addresses: &[IpAddr], source: &'static str, at: i64) -> HostNames {
    let mut entries: BTreeMap<IpAddr, Vec<String>> = addresses.iter()
        .map(|&address| (address.to_canonical(), Vec::new())).collect();
    let mut partial = false;
    for line in text.trim_start_matches('\u{feff}').lines() {
        let content = line.split_once('#').map_or(line, |(value, _)| value);
        let mut words = content.split_ascii_whitespace();
        let Some(address) = words.next().and_then(|word| word.parse::<IpAddr>().ok()) else { continue };
        let Some(names) = entries.get_mut(&address.to_canonical()) else { continue };
        for word in words.filter(|word| valid_name(word)) {
            let name = word.trim_end_matches('.').to_ascii_lowercase();
            if names.contains(&name) { continue; }
            if names.len() == MAX_NAMES {
                partial = true;
                break;
            }
            names.push(name);
        }
    }

    HostNames { at, source, partial, entries }
}

#[cfg(target_os = "linux")]
fn source_file() -> Result<(PathBuf, &'static str), String> {
    Ok((PathBuf::from("/etc/hosts"), "/etc/hosts"))
}

#[cfg(windows)]
fn source_file() -> Result<(PathBuf, &'static str), String> {
    let path = crate::checks::system_directory()?.join(r"drivers\etc\hosts");
    Ok((path, r"System32\drivers\etc\hosts"))
}

pub fn read(addresses: &[IpAddr]) -> Result<HostNames, String> {
    if addresses.is_empty() || addresses.len() > MAX_ADDRESSES {
        return Err("invalid-address-count".into());
    }
    let (path, source) = source_file()?;
    let mut bytes = Vec::new();
    File::open(path).map_err(|_| "hosts-open")?
        .take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes).map_err(|_| "hosts-read")?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err("hosts-too-large".into());
    }
    let mut result = find_names(&String::from_utf8_lossy(&bytes), addresses, source, crate::epoch());
    // Keep separate output keys for IPv4 and its mapped IPv6 representation.
    result.entries = addresses.iter().map(|&address| {
        (address, result.entries[&address.to_canonical()].clone())
    }).collect();
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_aliases_for_requested_ipv4_and_ipv6_only() {
        let v4 = "192.0.2.1".parse().unwrap();
        let v6 = "2001:db8::1".parse().unwrap();
        let missing = "192.0.2.2".parse().unwrap();
        let hosts = "\u{feff}192.0.2.1 Router.local router # ignore\n\
                     ::ffff:192.0.2.1 ROUTER.LOCAL route-a\n\
                     2001:0db8::1 v6.example. bad/name -bad.. invalid..\n\
                     192.0.2.3 unrelated";
        let result = find_names(hosts, &[v4, v6, missing], "test", 42);
        assert_eq!(result.entries[&v4], ["router.local", "router", "route-a"]);
        assert_eq!(result.entries[&v6], ["v6.example"]);
        assert!(result.entries[&missing].is_empty());
        assert_eq!(result.entries.len(), 3);
        assert!(!result.partial);
    }

    #[test]
    fn limits_names_per_address_and_does_not_count_duplicates() {
        let address = "192.0.2.1".parse().unwrap();
        let result = find_names("192.0.2.1 a A b c d e f g h\n192.0.2.1 a i",
            &[address], "test", 42);
        assert_eq!(result.entries[&address].len(), MAX_NAMES);
        assert!(result.partial);
    }

    #[test]
    fn validates_the_input_and_serializes_ip_keys() {
        assert!(read(&[]).is_err());
        let address="192.0.2.1".parse().unwrap();
        let result=find_names("192.0.2.1 test.local",&[address],"test",42);
        let output=serde_json::to_value(result).unwrap();
        assert_eq!(output["entries"]["192.0.2.1"][0],"test.local");
    }
}
