//! Explicit, single-shot, read-only host observations. No requests to DNS servers.
use serde::{Deserialize, Serialize};
use std::net::IpAddr;

#[derive(Clone, Debug, Serialize)]
pub struct Audit {
    pub at: i64,
    pub checks: Vec<Check>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Check {
    pub id: &'static str,
    pub value: Option<i32>,
    pub expected: i32,
    pub source: &'static str,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Server {
    pub adapter: String,
    pub ip: String,
}

#[derive(Debug, Serialize)]
pub struct Dns {
    pub at: i64,
    pub source: &'static str,
    pub servers: Vec<Server>,
    pub partial: bool,
}

impl Dns {
    fn insert(&mut self, device: &str, address: &str) {
        let (raw, scope) = address.split_once('%').map_or((address, None), |(a,b)| (a,Some(b)));
        let Ok(ip) = raw.parse::<IpAddr>() else { self.partial = true; return };
        if ip.is_multicast() || ip.is_unspecified() {
            self.partial = true;
            return;
        }
        let mut normalized = ip.to_string();
        if let Some(zone) = scope {
            if !ip.is_ipv6() || zone.is_empty() || zone.len() > 64 ||
                !zone.chars().all(|c| c.is_alphanumeric() || "._-".contains(c)) {
                self.partial = true;
                return;
            }
            normalized.push('%');
            normalized.push_str(zone);
        }
        let entry = Server { adapter: device.chars().take(256).collect(), ip: normalized };
        if self.servers.len() >= 128 { self.partial = true; }
        else if !self.servers.contains(&entry) { self.servers.push(entry); }
    }
}

pub use platform::{audit,dns};

#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use std::{fs::File,io::Read};

    fn bounded(path: &str) -> Option<String> {
        let mut data = String::new();
        File::open(path).ok()?.take(65537).read_to_string(&mut data).ok()?;
        (data.len() <= 65536).then_some(data)
    }

    const SECURE_BOOT: &str = "/sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c";

    fn decode_secure_boot(blob: &[u8]) -> Option<i32> {
        match blob {
            [_,_,_,_,value @ (0|1)] => Some(i32::from(*value)),
            _ => None,
        }
    }

    fn euid(data: &str) -> Option<i32> {
        let line = data.lines().find(|line| line.starts_with("Uid:"))?;
        let id = line.split_whitespace().nth(2)?.parse::<u32>().ok()?;
        Some(i32::from(id != 0))
    }

    pub fn audit() -> Result<Audit, String> {
        let mut checks = vec![Check {
            id:"standard", source:"/proc/self/status · Uid",
            value:bounded("/proc/self/status").as_deref().and_then(euid), expected:1,
        }];
        for (id,source,expected) in [
            ("aslr","/proc/sys/kernel/randomize_va_space",2),
            ("symlinks","/proc/sys/fs/protected_symlinks",1),
            ("hardlinks","/proc/sys/fs/protected_hardlinks",1),
            ("selinux","/sys/fs/selinux/enforce",1),
        ] {
            let value = bounded(source).and_then(|v| v.trim().parse::<i32>().ok())
                .filter(|v| (0..=expected).contains(v));
            checks.push(Check { id, source, value, expected });
        }
        let value = File::open(SECURE_BOOT).ok().and_then(|file|{
            let mut raw = Vec::new();
            file.take(6).read_to_end(&mut raw).ok()?;
            decode_secure_boot(&raw)
        });
        checks.push(Check { id:"secureboot", source:"efivarfs SecureBoot", value, expected:1 });
        Ok(Audit { at:crate::epoch(), checks })
    }

    #[cfg(test)]
    #[test]
    fn secure_boot_efi_variable_contains_attributes_and_one_byte() {
        assert_eq!(decode_secure_boot(&[6,0,0,0,1]),Some(1));
        assert_eq!(decode_secure_boot(&[6,0,0,0,0]),Some(0));
        assert_eq!(decode_secure_boot(&[6,0,0,0,2]),None);
        assert_eq!(decode_secure_boot(&[6,0,0,0,1,1]),None);
        assert_eq!(decode_secure_boot(&[1]),None);
    }

    fn parse(data: &str, label: &str, out: &mut Dns) {
        for line in data.lines() {
            let mut fields = line.split(['#',';']).next().unwrap_or("").split_whitespace();
            if fields.next() != Some("nameserver") { continue; }
            if let Some(ip) = fields.next() { out.insert(label, ip); }
            else { out.partial = true; }
        }
    }

    pub fn dns() -> Result<Dns,String> {
        let main = bounded("/etc/resolv.conf").ok_or("resolv.conf")?;
        let mut out = Dns { at:crate::epoch(),source:"/etc/resolv.conf",servers:vec![],partial:false };
        parse(&main,"/etc/resolv.conf",&mut out);
        if out.servers.iter().any(|s| matches!(s.ip.as_str(),"127.0.0.53"|"127.0.0.54")) {
            if let Some(upstream) = bounded("/run/systemd/resolve/resolv.conf") {
                parse(&upstream,"systemd-resolved",&mut out);
            } else { out.partial = true; }
        }
        Ok(out)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn effective_not_real_uid() {
            assert_eq!(euid("Uid:\t501\t0\t501\t501"),Some(0));
            assert_eq!(euid("Uid:\t0\t1000\t0\t0"),Some(1));
            assert_eq!(euid("Name: test"),None);
        }

        #[test]
        fn nameservers_only_ignore_search_suffixes_and_comments() {
            let mut s = Dns { at:1,source:"test",servers:vec![],partial:false };
            parse("search example.invalid\n# nameserver 1.2.3.4\n nameserver 127.0.0.53 # stub\nnameserver 2001:db8::1\nnameserver 127.0.0.53\noptions ndots:5","test",&mut s);
            assert_eq!(s.servers.len(),2);
            assert!(!s.partial);
            assert_eq!(s.servers[0].ip,"127.0.0.53");
        }
    }
}

#[cfg(windows)]
pub(crate) use platform::system_directory;

#[cfg(windows)]
mod platform {
    use super::*;
    use std::{io::Read, os::windows::process::CommandExt, process::{Command,Stdio},
        time::{Duration,Instant}, thread};

    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemDirectoryW(buf: *mut u16, count: u32) -> u32;
    }

    pub(crate) fn system_directory() -> Result<std::path::PathBuf, String> {
        let mut dir = [0u16; 32768];
        // The size is in UTF-16 code units, excluding the terminator on success.
        let n = unsafe { GetSystemDirectoryW(dir.as_mut_ptr(), dir.len() as u32) } as usize;
        if n == 0 || n >= dir.len() { return Err("system-directory".into()); }
        Ok(std::path::PathBuf::from(String::from_utf16(&dir[..n]).map_err(|_|"system-path")?))
    }

    // Only the two constant scripts below are accepted. Run as the signed-in user.
    fn query(script: &'static str) -> Result<Vec<u8>,String> {
        let system = system_directory()?;
        let ps = system.join(r"WindowsPowerShell\v1.0");
        let mut child = Command::new(ps.join("powershell.exe"))
            .current_dir(&system).env("PSModulePath",ps.join("Modules"))
            .args(["-NoLogo","-NonInteractive","-NoProfile","-Command",script])
            .creation_flags(0x08000000) // CREATE_NO_WINDOW
            .stdin(Stdio::null()).stderr(Stdio::null()).stdout(Stdio::piped())
            .spawn().map_err(|_|"powershell-unavailable")?;
        let pipe = child.stdout.take().ok_or("no-output")?;
        let reader = thread::spawn(move || {
            let mut result = Vec::new();
            pipe.take(131073).read_to_end(&mut result).map(|_|result)
        });
        let started = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(status)) if status.success() => break,
                Ok(Some(_)) => return Err("system-query".into()),
                Ok(None) if started.elapsed() < Duration::from_secs(12) =>
                    thread::sleep(Duration::from_millis(60)),
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("system-timeout".into());
                }
            }
        }
        let bytes = reader.join().map_err(|_|"read")?.map_err(|_|"read")?;
        if bytes.len() > 131072 { return Err("size".into()); }
        Ok(bytes)
    }

    const DNS: &str = r#"
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$ErrorActionPreference = 'Stop'
$WarningPreference = 'SilentlyContinue'
$rows = @(Get-DnsClientServerAddress | ForEach-Object {
  $adapter = $_.InterfaceAlias
  foreach ($ip in $_.ServerAddresses) {
    if ($ip) { [pscustomobject]@{adapter=[string]$adapter; ip=[string]$ip} }
  }
})
ConvertTo-Json -Compress -InputObject $rows
"#;

    const STATUS: &str = r#"
$ErrorActionPreference = 'Stop'
$WarningPreference = 'SilentlyContinue'
$out = [ordered]@{standard=$null; domain=$null; private=$null; public=$null; defender=$null; secureboot=$null}
try {
  $principal = [Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
  $out.standard = [int](-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator))
} catch {}
try {
  foreach ($p in (Get-NetFirewallProfile -PolicyStore ActiveStore)) {
    $id = $p.Name.ToString().ToLowerInvariant()
    if ($id -in @('domain','private','public')) {
      if ($p.Enabled.ToString() -eq 'True') { $out[$id]=1 }
      if ($p.Enabled.ToString() -eq 'False') { $out[$id]=0 }
    }
  }
} catch {}
try {
  $mp = Get-MpComputerStatus
  if ($mp.AMRunningMode -eq 'Normal' -and $null -ne $mp.RealTimeProtectionEnabled) {
    $out.defender = [int]$mp.RealTimeProtectionEnabled
  }
} catch {}
try {
  $value = Get-ItemPropertyValue -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\SecureBoot\State' -Name 'UEFISecureBootEnabled' -ErrorAction Stop
  if ($value -is [int] -and $value -in @(0,1)) { $out.secureboot = $value }
} catch {}
ConvertTo-Json -Compress -InputObject $out
"#;

    pub fn dns() -> Result<Dns,String> {
        let data = query(DNS)?;
        let rows: Vec<Server> = serde_json::from_slice(&data).map_err(|_|"dns-format")?;
        let mut out = Dns { at:crate::epoch(),source:"Get-DnsClientServerAddress",servers:vec![],partial:false };
        for s in rows { out.insert(&s.adapter,&s.ip); }
        Ok(out)
    }

    pub fn audit() -> Result<Audit,String> {
        let data = query(STATUS)?;
        let values: serde_json::Value = serde_json::from_slice(&data).map_err(|_|"audit-format")?;
        let mut checks = vec![];
        for id in ["standard","domain","private","public","defender","secureboot"] {
            let source = match id {
                "standard" => "WindowsPrincipal · Administrator",
                "secureboot" => "UEFISecureBootEnabled (registry state)",
                "defender" => "Get-MpComputerStatus · RealTimeProtectionEnabled",
                _ => "Get-NetFirewallProfile · ActiveStore",
            };
            let value = values[id].as_i64().filter(|v| *v == 0 || *v == 1).map(|v|v as i32);
            checks.push(Check { id, source, value, expected:1 });
        }
        Ok(Audit { at:crate::epoch(), checks })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn address_validation_and_bounds() {
        let mut s = Dns { at:1,source:"test",servers:vec![],partial:false };
        for bad in ["invalid","::","224.0.0.1","127.0.0.1%1","fe80::1%/"] { s.insert("a",bad); }
        assert!(s.servers.is_empty() && s.partial);
        s.insert("a","fe80::1%3");
        s.insert("a","fe80::1%3");
        s.insert("b","fe80::1%3");
        assert_eq!(s.servers.len(),2);
        for n in 1..160 { s.insert("a",&format!("192.0.2.{n}")); }
        assert_eq!(s.servers.len(),128);
    }

    #[test]
    fn real_host_read_is_structured() {
        let result = audit().expect("host status");
        assert_eq!(result.checks.len(),6);
        assert!(result.checks[0].value.is_some());
        assert!(result.checks.iter().filter(|c| c.value.is_some()).count() >= 2);
        let config = dns().expect("resolver configuration");
        assert!(config.at > 0 && config.servers.len() <= 128);
        assert!(config.servers.iter().all(|s| !s.ip.is_empty()));
    }
}
