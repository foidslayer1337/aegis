//! Local DB-IP Country Lite lookup. No resolver, sockets, paths or outbound client.
use std::net::{IpAddr, SocketAddr};
use std::collections::BTreeMap;

const DB:&[u8]=include_bytes!("../countries.bin");

fn country(table:&'static [u8], ip:&[u8])->Option<&'static str>{
    let n=ip.len();
    let width=n*2+2;
    let (mut low,mut high)=(0,table.len()/width);
    while low<high {
        let mid=low+(high-low)/2;
        let row=&table[mid*width..(mid+1)*width];
        if ip < &row[..n] { high=mid; }
        else if ip > &row[n..2*n] { low=mid+1; }
        else {
            let code=std::str::from_utf8(&row[2*n..]).ok()?;
            return (code!="ZZ" && code.bytes().all(|c|c.is_ascii_uppercase())).then_some(code);
        }
    }
    None
}

fn locate(endpoint:&str)->&'static str {
    let Ok(addr)=endpoint.parse::<SocketAddr>() else {return "unknown"};
    let ip=addr.ip().to_canonical();
    if ip.is_loopback(){return "loopback";}
    let Ok(header)=<&[u8;4]>::try_from(DB.get(..4).unwrap_or_default()) else {return "unknown"};
    let skip=4+u32::from_be_bytes(*header) as usize*10;
    if skip>DB.len(){return "unknown";}
    match ip {
        IpAddr::V4(v)=>{
            let [a,b,c,_]=v.octets();
            if v.is_private()||v.is_link_local()||(a==100 && (64..=127).contains(&b)) {
                return "private";
            }
            if v.is_documentation()||a==0||a>=224||(a==198&&(18..=19).contains(&b))
                ||(a==192 && b==0 && c==0)||(a==192 && b==88 && c==99){return "special";}
            country(&DB[4..skip],&v.octets())
        },
        IpAddr::V6(v)=>{
            let [a,b,..]=v.segments();
            if a&0xfe00==0xfc00 || a&0xffc0==0xfe80 {return "private";}
            if a&0xe000!=0x2000 || (a==0x2001 && (b==0x0db8||b<0x200)) ||
                (a==0x3fff&&b<=0x0fff)||a==0x2002 {return "special";}
            country(&DB[skip..],&v.octets())
        }
    }.unwrap_or("unknown")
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
}
