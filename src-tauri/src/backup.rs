use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Backup {
    schema: String,
    settings: Settings,
    alerts: Alerts,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    en: bool,
    quiet: bool,
    eco: bool,
    tray: bool,
    #[serde(default, rename="closeToTray")]
    close_to_tray: bool,
    interval: u8,
    color: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
struct Alerts {
    enabled: bool,
    skip_trusted: bool,
    muted_until: u8,
    quiet: bool,
    from: u8,
    until: u8,
    kinds: Vec<String>,
    limits: Limits,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Limits {
    cpu: u16,
    ram: u16,
    down: u16,
    up: u16,
}

pub fn prepare(value: Value) -> Result<Vec<u8>, String> {
    let b: Backup = serde_json::from_value(value).map_err(|_| "Invalid settings backup")?;
    let kinds = ["appeared", "returned", "gateway", "listener", "cpu", "ram", "down", "up"];
    let valid_percent = |value| [0,50,70,80,90,95].contains(&value);
    let valid_rate = |value| [0,1,2,5,10,20,50,100,250].contains(&value);
    if b.schema != "aegis.settings.v1"
        || !["jade","ice"].contains(&b.settings.color.as_str())
        || ![2,5,10].contains(&b.settings.interval)
        || (b.settings.close_to_tray && !b.settings.tray)
        || b.alerts.muted_until != 0
        || b.alerts.from > 23 || b.alerts.until > 23
        || b.alerts.kinds.len() > kinds.len()
        || !b.alerts.kinds.iter().all(|k| kinds.contains(&k.as_str()))
        || !valid_percent(b.alerts.limits.cpu) || !valid_percent(b.alerts.limits.ram)
        || !valid_rate(b.alerts.limits.down) || !valid_rate(b.alerts.limits.up)
    {
        return Err("Invalid settings backup".into());
    }
    serde_json::to_vec_pretty(&b).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn old_tray_backups_keep_normal_window_close() {
        let mut settings = json!({
            "en": false, "quiet": false, "eco": false, "tray": true, "interval": 2, "color": "jade"
        });
        let old: Settings = serde_json::from_value(settings.clone()).unwrap();
        assert!(!old.close_to_tray);

        settings["closeToTray"] = json!(true);
        let opted_in: Settings = serde_json::from_value(settings.clone()).unwrap();
        assert!(opted_in.close_to_tray);
        assert_eq!(serde_json::to_value(opted_in).unwrap(), settings);
    }
}
