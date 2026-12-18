//! Offline DB-IP country and IPtoASN range lookup.
use serde::Serialize;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::collections::BTreeMap;

const DB:&[u8]=include_bytes!("../countries.bin");
const ASN_DB: &[u8] = include_bytes!("../asn.bin");

fn range_row<'a>(table:&'a [u8], ip:&[u8], value_width:usize)->Option<&'a [u8]>{
    let n=ip.len();
    let width=n*2+value_width;
    let (mut low,mut high)=(0,table.len()/width);
    while low<high {
        let mid=low+(high-low)/2;
        let row=&table[mid*width..(mid+1)*width];
        if ip < &row[..n] { high=mid; }
        else if ip > &row[n..2*n] { low=mid+1; }
        else { return Some(row); }
    }
    None
}

fn country(table:&'static [u8], ip:&[u8])->Option<&'static str>{
    let code=std::str::from_utf8(&range_row(table,ip,2)?[2*ip.len()..]).ok()?;
    (code!="ZZ" && code.bytes().all(|c|c.is_ascii_uppercase())).then_some(code)
}

fn scope(ip:IpAddr)->&'static str {
    if ip.is_loopback(){return "loopback";}
    match ip {
        IpAddr::V4(v)=>{
            let [a,b,c,_]=v.octets();
            if v.is_private()||v.is_link_local()||(a==100 && (64..=127).contains(&b)) {
                return "private";
            }
            if v.is_documentation()||a==0||a>=224||(a==198&&(18..=19).contains(&b))
                ||(a==192 && b==0 && c==0)||(a==192 && b==88 && c==99){return "special";}
        },
        IpAddr::V6(v)=>{
            let [a,b,..]=v.segments();
            if a&0xfe00==0xfc00 || a&0xffc0==0xfe80 {return "private";}
            if a&0xe000!=0x2000 || (a==0x2001 && (b==0x0db8||b<0x200)) ||
                (a==0x3fff&&b<=0x0fff)||a==0x2002 {return "special";}
        }
    }
    "public"
}

fn country_for(ip:IpAddr)->Option<&'static str>{
    let count=u32::from_be_bytes(DB.get(..4)?.try_into().ok()?) as usize;
    let split=4+count.checked_mul(10)?;
    match ip {
        IpAddr::V4(v)=>country(DB.get(4..split)?,&v.octets()),
        IpAddr::V6(v)=>country(DB.get(split..)?,&v.octets()),
    }
}

fn locate(endpoint:&str)->&'static str {
    let Ok(addr)=endpoint.parse::<SocketAddr>() else {return "unknown"};
    let ip=addr.ip().to_canonical();
    let kind=scope(ip);
    if kind=="public" {country_for(ip).unwrap_or("unknown")} else {kind}
}

#[derive(Debug, Serialize)]
pub struct AutonomousSystem {
    number: u32,
    name: Option<&'static str>,
    range_start: IpAddr,
    range_end: IpAddr,
}

fn autonomous_system(db: &'static [u8], ip: IpAddr) -> Option<AutonomousSystem> {
    let count4 = u32::from_be_bytes(db.get(..4)?.try_into().ok()?) as usize;
    let count6 = u32::from_be_bytes(db.get(4..8)?.try_into().ok()?) as usize;
    let end4 = 8usize.checked_add(count4.checked_mul(12)?)?;
    let end6 = end4.checked_add(count6.checked_mul(36)?)?;
    let (start, end, value) = match ip {
        IpAddr::V4(v) => {
            let row = range_row(db.get(8..end4)?, &v.octets(), 4)?;
            let start: [u8; 4] = row[..4].try_into().ok()?;
            let end: [u8; 4] = row[4..8].try_into().ok()?;
            (IpAddr::from(Ipv4Addr::from(start)), IpAddr::from(Ipv4Addr::from(end)), &row[8..])
        }
        IpAddr::V6(v) => {
            let row = range_row(db.get(end4..end6)?, &v.octets(), 4)?;
            let start: [u8; 16] = row[..16].try_into().ok()?;
            let end: [u8; 16] = row[16..32].try_into().ok()?;
            (IpAddr::from(Ipv6Addr::from(start)), IpAddr::from(Ipv6Addr::from(end)), &row[32..])
        }
    };
    let offset = u32::from_be_bytes(value.try_into().ok()?) as usize;
    let record = db.get(end6.checked_add(offset)?..)?;
    let number = u32::from_be_bytes(record.get(..4)?.try_into().ok()?);
    let length = u16::from_be_bytes(record.get(4..6)?.try_into().ok()?) as usize;
    let name = std::str::from_utf8(record.get(6..6 + length)?).ok()?;
    let name = (!name.is_empty() && name != "-").then_some(name);
    Some(AutonomousSystem { number, name, range_start: start, range_end: end })
}

#[derive(Debug, Serialize)]
pub struct IpInfo {
    ip: String,
    family: u8,
    scope: &'static str,
    country: Option<&'static str>,
    autonomous_system: Option<AutonomousSystem>,
}

pub fn inspect(input: &str) -> Result<IpInfo, &'static str> {
    if input.len() > 96 {
        return Err("invalid-ip");
    }
    let value = input.trim();
    let ip = value
        .parse::<IpAddr>()
        .or_else(|_| value.parse::<SocketAddr>().map(|addr| addr.ip()))
        .map_err(|_| "invalid-ip")?
        .to_canonical();
    let kind = scope(ip);
    Ok(IpInfo {
        ip: ip.to_string(),
        family: if ip.is_ipv4() { 4 } else { 6 },
        scope: kind,
        country: (kind == "public").then(|| country_for(ip)).flatten(),
        autonomous_system: (kind == "public").then(|| autonomous_system(ASN_DB, ip)).flatten(),
    })
}

pub fn lookup(remotes:Vec<String>)->Result<BTreeMap<String,&'static str>,String>{
    if remotes.len()>4096 || remotes.iter().any(|e|e.len()>96){
        return Err("Invalid endpoint batch".into());
    }
    Ok(remotes.into_iter().map(|s|{let v=locate(&s);(s,v)}).collect())
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn exact_boundaries_and_gaps(){
        let data=b"\x01\x03PL\x05\x09DE";
        for (ip,code) in [(0,None),(1,Some("PL")),(3,Some("PL")),(4,None),(5,Some("DE")),(9,Some("DE")),(10,None)]{
            assert_eq!(country(data,&[ip]),code);
        }
        assert_eq!(country(b"\x01\x03ZZ",&[2]),None);
    }
    #[test]
    fn local_and_documentation_endpoints_never_get_a_country(){
        for addr in ["127.0.0.1:443","[::1]:80","[::ffff:127.0.0.1]:25"]{
            assert_eq!(locate(addr),"loopback");
        }
        for addr in ["10.1.1.1:80","100.65.0.9:80","[fd00::111]:53","[fe80::1%12]:443"]{
            assert_eq!(locate(addr),"private");
        }
        for addr in ["192.0.2.1:80","[2001:db8::23]:443","[::]:0","224.1.1.1:53"]{
            assert_eq!(locate(addr),"special");
        }
        assert_eq!(locate("host.example:443"),"unknown");
        assert!(lookup(vec!["".into();4097]).is_err());
    }
    #[test]
    fn real_index_covers_v4_and_v6(){
        assert_eq!(locate("8.8.8.8:53"),"US");
        assert_eq!(locate("[::ffff:8.8.8.8]:53"),"US");
        assert_eq!(locate("[2001:4860:4860::8888]:53").len(),2);
    }

    #[test]
    fn real_inspector_resolves_both_families_and_mapped_endpoints() {
        let ipv4 = inspect(" [::ffff:1.1.1.1]:443 ").unwrap();
        assert_eq!((ipv4.ip.as_str(), ipv4.family, ipv4.scope), ("1.1.1.1", 4, "public"));
        let asn = ipv4.autonomous_system.unwrap();
        assert_eq!(asn.number, 13335);
        assert!(asn.range_start <= "1.1.1.1".parse::<IpAddr>().unwrap());
        assert!(asn.range_end >= "1.1.1.1".parse::<IpAddr>().unwrap());
        assert!(asn.name.unwrap().contains("CLOUDFLARE"));
        let ipv6 = inspect("2606:4700:4700::1111").unwrap();
        assert_eq!(ipv6.family, 6);
        let asn = ipv6.autonomous_system.unwrap();
        let address: IpAddr = ipv6.ip.parse().unwrap();
        assert_eq!(asn.number, 13335);
        assert!(asn.range_start.is_ipv6() && asn.range_end.is_ipv6());
        assert!(asn.range_start <= address && address <= asn.range_end);
    }

    #[test]
    fn inspector_reports_local_scopes_without_public_attribution() {
        for (input, expected) in [
            ("192.168.1.2", "private"), ("100.65.0.2", "private"),
            ("[fe80::1%12]:443", "private"), ("[::1]:80", "loopback"),
            ("192.0.2.1:80", "special"), ("2001:db8::23", "special"),
        ] {
            let result = inspect(input).unwrap();
            assert_eq!(result.scope, expected);
            assert!(result.country.is_none() && result.autonomous_system.is_none());
        }
        for invalid in ["", "example.test", "1.1.1.1/24", "1.1.1.1:99999", "1.1.1.999"] {
            assert_eq!(inspect(invalid).unwrap_err(), "invalid-ip");
        }
        assert!(inspect(&" ".repeat(97)).is_err());
        assert!(autonomous_system(b"bad index", "1.1.1.1".parse().unwrap()).is_none());
    }
}
