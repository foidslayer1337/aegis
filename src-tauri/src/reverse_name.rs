use dns_lookup::LookupErrorKind;
use serde::Serialize;
use std::net::IpAddr;

pub(crate) fn listed(lan:&crate::lan::Lan, age:std::time::Duration, adapter:&str, address:IpAddr)->bool{
    age.as_secs()<60 && lan.neighbors_ok &&
        lan.neighbors.iter().any(|entry|entry.adapter==adapter&&entry.ip==address)
}

#[derive(Serialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
enum Outcome {
    Named,
    NoName,
    Temporary,
    Unavailable,
    TimedOut,
}

#[derive(Serialize)]
pub struct ResultView {
    address: IpAddr,
    observed_at: i64,
    outcome: Outcome,
    name: Option<String>,
}

pub fn supported(address: IpAddr) -> bool {
    match address.to_canonical() {
        IpAddr::V4(ip) => !(ip.is_unspecified() || ip.is_loopback() || ip.is_multicast() || ip.is_broadcast()),
        IpAddr::V6(ip) => !(ip.is_unspecified() || ip.is_loopback() || ip.is_multicast() || ip.is_unicast_link_local()),
    }
}

fn outcome(kind: LookupErrorKind) -> Outcome {
    match kind {
        LookupErrorKind::NoName | LookupErrorKind::NoData => Outcome::NoName,
        LookupErrorKind::Again => Outcome::Temporary,
        _ => Outcome::Unavailable,
    }
}

impl ResultView {
    fn new(address: IpAddr, outcome: Outcome, name: Option<String>) -> Self {
        Self {address, observed_at:crate::epoch(), outcome, name}
    }

    pub fn timed_out(address: IpAddr) -> Self {
        Self::new(address, Outcome::TimedOut, None)
    }
}

pub fn read(address: IpAddr) -> ResultView {
    match dns_lookup::lookup_addr(&address.to_canonical()) {
        Ok(name) if crate::host_names::valid_name(&name) =>
            ResultView::new(address, Outcome::Named, Some(name)),
        Ok(_) => ResultView::new(address, Outcome::Unavailable, None),
        Err(error) => ResultView::new(address, outcome(error.kind()), None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_usable_unscoped_addresses_are_eligible() {
        for raw in ["127.0.0.1", "::ffff:127.0.0.1", "::", "ff02::1", "fe80::1", "255.255.255.255"] {
            assert!(!supported(raw.parse().unwrap()), "{raw}");
        }
        for raw in ["192.0.2.1", "fd00::1", "2001:db8::1", "::ffff:192.0.2.1"] {
            assert!(supported(raw.parse().unwrap()), "{raw}");
        }
    }

    #[test]
    fn no_name_does_not_hide_temporary_or_local_failures() {
        assert_eq!(outcome(LookupErrorKind::NoName), Outcome::NoName);
        assert_eq!(outcome(LookupErrorKind::NoData), Outcome::NoName);
        assert_eq!(outcome(LookupErrorKind::Again), Outcome::Temporary);
        assert_eq!(outcome(LookupErrorKind::Family), Outcome::Unavailable);
        let response=serde_json::to_value(ResultView::timed_out("192.0.2.1".parse().unwrap())).unwrap();
        assert_eq!(response["outcome"],"timed_out");
        assert!(response["name"].is_null());
    }

    #[test]
    fn current_adapter_and_recent_native_evidence_are_required() {
        use crate::lan::{Lan, Neighbor};
        use std::time::Duration;
        let address="192.0.2.1".parse().unwrap();
        let mut lan=Lan{
            neighbors_ok:true,
            neighbors:vec![Neighbor{adapter:"wlan0".into(),ip:address,
                mac:"02:00:00:00:00:01".into(),state:"cached"}],
            ..Lan::default()
        };
        assert!(listed(&lan, Duration::from_secs(59),"wlan0",address));
        assert!(!listed(&lan,Duration::from_secs(60),"wlan0",address));
        assert!(!listed(&lan,Duration::ZERO,"eth0",address));
        assert!(!listed(&lan,Duration::ZERO,"wlan0","192.0.2.2".parse().unwrap()));
        lan.neighbors_ok=false;
        assert!(!listed(&lan,Duration::ZERO,"wlan0",address));
    }
}
