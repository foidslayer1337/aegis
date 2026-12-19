use serde::{Deserialize, Serialize};
use std::{collections::HashSet, net::IpAddr};

#[derive(Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Coverage {
    Complete,
    Partial,
    Unavailable,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Sampling {
    Live,
    Paused,
    Unavailable,
}

#[derive(Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Evidence {
    Reachable,
    Static,
    Cached,
    Checking,
    Stale,
    Past,
    Unknown,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Device {
    adapter: String,
    mac: String,
    label: Option<String>,
    trusted: bool,
    first_seen: i64,
    last_seen: i64,
    state: Evidence,
    addresses: Vec<IpAddr>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Inventory {
    schema: String,
    source: String,
    observed_at: i64,
    coverage: Coverage,
    sampling: Sampling,
    devices: Vec<Device>,
}

fn valid_mac(mac: &str) -> bool {
    mac.len() == 17 && mac.bytes().enumerate().all(|(i, byte)| {
        if i % 3 == 2 { byte == b':' } else { byte.is_ascii_hexdigit() }
    })
}

pub fn prepare(view: Inventory) -> Result<Vec<u8>, String> {
    if view.schema != "aegis.inventory.v1" || view.observed_at <= 0 ||
        view.source.is_empty() || view.source.len() > 256 ||
        !(1..=1280).contains(&view.devices.len()) ||
        view.devices.iter().map(|d| d.addresses.len()).sum::<usize>() > 4096
    {
        return Err("Invalid inventory metadata or size".to_owned());
    }

    let mut identities = HashSet::new();
    for device in &view.devices {
        let current = device.last_seen == view.observed_at;
        let consistent = match (&view.coverage, &device.state) {
            (Coverage::Unavailable, Evidence::Unknown) => true,
            (Coverage::Partial, Evidence::Unknown) | (Coverage::Complete, Evidence::Past) => !current,
            (Coverage::Unavailable, _) | (_, Evidence::Past | Evidence::Unknown) => false,
            _ => current,
        };
        if !consistent || device.first_seen <= 0 || device.last_seen < device.first_seen ||
            device.last_seen > view.observed_at || device.adapter.is_empty() ||
            device.adapter.len() > 1024 || !valid_mac(&device.mac) ||
            device.label.as_ref().is_some_and(|s| s.encode_utf16().count() > 48) ||
            !identities.insert((&device.adapter, device.mac.to_ascii_uppercase())) ||
            !(1..=1024).contains(&device.addresses.len())
        {
            return Err("Invalid inventory device".to_owned());
        }
    }

    let mut output = serde_json::to_vec_pretty(&view).map_err(|error| error.to_string())?;
    output.push(b'\n');
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn fixture() -> Value {
        json!({
            "schema": "aegis.inventory.v1",
            "source": "iproute2",
            "observed_at": 200,
            "coverage": "partial",
            "sampling": "paused",
            "devices": [{
                "adapter": "eth0", "mac": "02:01:02:03:04:05", "label": "Router",
                "trusted": true, "first_seen": 100, "last_seen": 150, "state": "unknown",
                "addresses": ["192.0.2.1", "2001:db8::1"]
            }]
        })
    }

    #[test]
    fn writes_dual_stack_observations_and_coverage() {
        let input = fixture();
        let output = prepare(serde_json::from_value(input.clone()).unwrap()).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&output).unwrap(), input);
    }

    #[test]
    fn rejects_invalid_addresses_and_undeclared_fields() {
        let mut input = fixture();
        input["devices"][0]["addresses"][0] = json!("invalid");
        assert!(serde_json::from_value::<Inventory>(input).is_err());
        let mut input = fixture();
        input["path"] = json!("anywhere.json");
        assert!(serde_json::from_value::<Inventory>(input).is_err());
    }

    #[test]
    fn rejects_unsubstantiated_status_and_impossible_times() {
        let mut input = fixture();
        input["devices"][0]["state"] = json!("reachable");
        assert!(prepare(serde_json::from_value(input).unwrap()).is_err());
        let mut input = fixture();
        input["devices"][0]["first_seen"] = json!(160);
        assert!(prepare(serde_json::from_value(input).unwrap()).is_err());
    }
}
