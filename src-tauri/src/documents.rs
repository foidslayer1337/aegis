//! Fixed numeric report formats. The PDF contains only generated ASCII labels and numbers.
use crate::reports::Bucket;
use std::fmt::Write as _;

fn field(n:Option<f64>)->String{n.map(|v|format!("{v:.2}")).unwrap_or_default()}
fn integer(n:Option<u64>)->String{n.map(|v|v.to_string()).unwrap_or_default()}

fn csv(rows:&[Bucket])->String{
    let mut out=String::from("local_start,start_ms,end_ms,samples,cpu_avg_pct,cpu_peak_pct,ram_avg_pct,ram_peak_pct,gpu_avg_pct,gpu_peak_pct,tcp_peak,rx_peak_Bps,tx_peak_Bps,rx_bytes,tx_bytes,observed_ms\n");
    for r in rows{
        let _=writeln!(out,"{}",[
            r.slot.label(),r.slot.start.to_string(),r.slot.end.to_string(),r.count.to_string(),
            field(r.cpu),field(r.cpu_peak),field(r.ram),field(r.ram_peak),field(r.gpu),field(r.gpu_peak),
            r.tcp_peak.map(|x|x.to_string()).unwrap_or_default(),field(r.down_peak),field(r.up_peak),
            integer(r.rx),integer(r.tx),r.observed_ms.to_string()
        ].join(","));
    }
    out
}

pub fn comparison_csv(report:&crate::reports::Comparison)->Vec<u8>{
    let current=csv(&report.current);
    let previous=csv(&report.previous);
    let mut out=String::new();
    if let Some(header)=current.lines().next(){let _=writeln!(out,"window,{header}");}
    for (name,data) in [("current",current),("previous",previous)]{
        for line in data.lines().skip(1){let _=writeln!(out,"{name},{line}");}
    }
    out.into_bytes()
}

fn text(page:&mut String,x:i32,y:i32,font:&str,size:u8,label:&str){
    debug_assert!(label.is_ascii()&&!label.contains(['(',')','\\']));
    let _=writeln!(page,"BT /{font} {size} Tf {x} {y} Td ({label}) Tj ET");
}
fn amount(bytes:Option<u64>)->String{
    let Some(value)=bytes else{return "--".into()};
    let mut n=value as f64;
    let mut unit="B";
    for next in ["KiB","MiB","GiB","TiB","PiB","EiB"]{
        if n<1024. {break;}
        n/=1024.;
        unit=next;
    }
    format!("{n:.1} {unit}")
}
fn percent(n:Option<f64>)->String{
    n.map(|v|format!("{v:.1}%")).unwrap_or_else(||"--".into())
}
fn total(values:impl Iterator<Item=Option<u64>>)->Option<u64>{
    values.flatten().reduce(u64::saturating_add)
}

fn pdf(rows:&[Bucket])->Vec<u8>{
    let mut p=String::from("0.035 0.090 0.100 rg 0 716 595 126 re f\n0.23 0.88 0.67 rg\n");
    text(&mut p,32,802,"B",20,"AEGIS    /    Activity report");
    p.push_str("0.87 0.94 0.92 rg\n");
    let range=format!("{}   -   {}    /    interval starts",rows[0].slot.label(),rows.last().unwrap().slot.label());
    text(&mut p,32,779,"R",10,&range);
    let minutes=rows.iter().map(|r|r.observed_ms).sum::<u64>() as f64/60000.;
    for (x,name,value) in [
        (32,"RECEIVED",amount(total(rows.iter().map(|r|r.rx)))),
        (175,"SENT",amount(total(rows.iter().map(|r|r.tx)))),
        (300,"OBSERVED",format!("{minutes:.1} min")),
        (440,"SAMPLES",rows.iter().map(|r|r.count).sum::<i64>().to_string())] {
        text(&mut p,x,751,"B",8,name);
        text(&mut p,x,732,"B",14,&value);
    }
    p.push_str("0.04 0.17 0.18 rg\n");
    text(&mut p,32,689,"B",12,"Counter changes by period");
    text(&mut p,401,689,"R",9,"RX in green   /   TX in blue");
    let peak=rows.iter().flat_map(|r|[r.rx,r.tx]).flatten().max().unwrap_or(1).max(1) as f64;
    let step=525./rows.len() as f64;
    for (i,r) in rows.iter().enumerate(){
        let x=34.+i as f64*step;
        for (j,(size,color)) in [(r.rx,"0.05 0.60 0.44"),(r.tx,"0.12 0.40 0.78")].iter().enumerate(){
            if let Some(size)=size{
                let h=(*size as f64/peak)*58.;
                let _=writeln!(p,"{color} rg {:.2} 613 {:.2} {h:.2} re f",x+j as f64*step*0.41,step*0.37);
            }
        }
    }
    p.push_str("0.04 0.17 0.18 rg 32 612 531 0.6 re f\n");
    for (x,label) in [(32,"LOCAL START"),(172,"N"),(210,"CPU"),(265,"RAM"),(320,"GPU"),(373,"TCP"),(418,"RX"),(494,"TX")]{
        text(&mut p,x,590,"B",8,label);
    }
    for (i,r) in rows.iter().enumerate(){
        let y=568-i as i32*15;
        if i%2==0{let _=writeln!(p,"0.94 0.97 0.96 rg 28 {} 539 15 re f",y-4);}
        p.push_str("0.04 0.16 0.17 rg\n");
        for (x,label) in [(32,r.slot.label()),(172,r.count.to_string()),(210,percent(r.cpu)),
            (265,percent(r.ram)),(320,percent(r.gpu)),
            (373,r.tcp_peak.map(|v|v.to_string()).unwrap_or_else(||"--".into())),
            (418,amount(r.rx)),(494,amount(r.tx))]{
            text(&mut p,x,y,"M",8,&label);
        }
    }
    text(&mut p,32,84,"R",9,"N = samples. CPU, RAM and GPU are sample means. TCP is the observed peak. -- = unavailable.");
    text(&mut p,32,68,"R",9,"RX/TX are observed adapter bytes assigned to sample end times. VPN paths may overlap.");
    text(&mut p,32,52,"R",9,"Gaps, resets and legacy samples are excluded from byte totals. No extrapolation.");
    text(&mut p,32,28,"B",8,"AEGIS     /     LOCAL REPORT                                                                                                         1 / 1");
    page(p)
}

fn page(p: String) -> Vec<u8> {
    let objects=[
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Count 1 /Kids [3 0 R] >>".into(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /R 4 0 R /B 5 0 R /M 6 0 R >> >> /Contents 7 0 R >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>".into(),
        format!("<< /Length {} >>\nstream\n{}endstream",p.len(),p)
    ];
    let mut output=String::from("%PDF-1.4\n");
    let mut offsets=vec![];
    for (i,obj) in objects.iter().enumerate(){
        offsets.push(output.len());
        let _=writeln!(output,"{} 0 obj\n{}\nendobj",i+1,obj);
    }
    let pos=output.len();
    output.push_str("xref\n0 8\n0000000000 65535 f \n");
    for offset in offsets{let _=writeln!(output,"{offset:010} 00000 n ");}
    let _=writeln!(output,"trailer\n<< /Size 8 /Root 1 0 R >>\nstartxref\n{pos}\n%%EOF");
    output.into_bytes()
}

pub fn encode(rows:&[Bucket],kind:&str)->Result<Vec<u8>,String>{
    if rows.is_empty()||rows.len()>31{return Err("Invalid period count".into());}
    match kind {
        "csv"=>Ok(csv(rows).into_bytes()),
        "json"=>serde_json::to_vec_pretty(&serde_json::json!({
            "schema":"aegis.aggregate.v1","bytes":"observed adapter deltas assigned at sample end",
            "duration":"milliseconds","rates":"bytes per second","percent":"0..100",
            "periods":rows
        })).map_err(|e|e.to_string()),
        "pdf"=>Ok(pdf(rows)),
        _=>Err("Unknown format".into()),
    }
}

pub fn encode_audit(audit: &crate::checks::Audit, format: &str) -> Result<Vec<u8>, String> {
    let result = |value: Option<i32>, expected| match value {
        Some(observed) if observed == expected => "met",
        Some(_) => "review",
        None => "unknown",
    };
    match format {
        "json" => serde_json::to_vec_pretty(&serde_json::json!({
            "schema": "aegis.audit.v1",
            "at": audit.at,
            "checks": audit.checks,
        })).map_err(|e| e.to_string()),
        "csv" => {
            let mut out = String::from("unix_ms,check,observed,expected,result,source\n");
            for c in &audit.checks {
                let value = c.value.map(|n| n.to_string()).unwrap_or_default();
                let source = c.source.replace('"', "\"\"");
                let _ = writeln!(out,"{},{},{},{},{},\"{}\"",audit.at,c.id,value,c.expected,
                    result(c.value,c.expected), source);
            }
            Ok(out.into_bytes())
        },
        "pdf" => {
            let mut p = String::from("0.035 0.090 0.100 rg 0 736 595 106 re f\n0.23 0.88 0.67 rg\n");
            text(&mut p,32,800,"B",20,"AEGIS    /    Local audit");
            p.push_str("0.87 0.94 0.92 rg\n");
            let utc = time::OffsetDateTime::from_unix_timestamp(audit.at.div_euclid(1000))
                .map_err(|_| "Invalid audit timestamp")?;
            text(&mut p,32,774,"M",10,&format!("UTC {} {:02}:{:02}:{:02}", utc.date(), utc.hour(), utc.minute(), utc.second()));
            p.push_str("0.04 0.17 0.18 rg\n");
            text(&mut p,32,704,"B",11,"CHECK / SOURCE");
            text(&mut p,331,704,"B",10,"OBSERVED  EXPECTED  RESULT");
            for (i,c) in audit.checks.iter().enumerate() {
                let y = 663 - i as i32*67;
                let origin: String = c.source.chars().map(|char| {
                    if char.is_ascii_graphic() && !['(',')','\\'].contains(&char) { char } else { ' ' }
                }).take(100).collect();
                let value = c.value.map(|n|n.to_string()).unwrap_or_else(|| "--".into());
                text(&mut p,32,y,"B",13,c.id);
                text(&mut p,32,y-17,"M",8,&origin);
                text(&mut p,332,y,"M",11,&format!("{value:8}  {:8}  {}",c.expected,result(c.value,c.expected)));
                let _ = writeln!(p,"0.82 0.88 0.87 RG 32 {} m 562 {} l S",y-28,y-28);
            }
            text(&mut p,32,86,"R",9,"This report covers the listed settings at the time of the local read.");
            text(&mut p,32,69,"R",9,"Review means the observed value differs. Unknown means the value was unavailable.");
            text(&mut p,32,28,"B",8,"AEGIS     /     LOCAL AUDIT");
            Ok(page(p))
        },
        _ => Err("Unknown format".into()),
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::{history::History,reports::Slot};
    #[test]
    fn formats_preserve_missing_values_and_pdf_offsets(){
        let h=History::open(rusqlite::Connection::open_in_memory().unwrap()).unwrap();
        let slots:Vec<_>=(0..31).map(|i|Slot{start:i*86400000,end:(i+1)*86400000,offset:60}).collect();
        let rows=h.report(&slots).unwrap();
        let lines=csv(&rows);
        assert_eq!(lines.lines().count(),32);
        assert!(lines.lines().all(|l|l.split(',').count()==16));
        assert!(encode(&rows,"xml").is_err());
        let data:serde_json::Value=serde_json::from_slice(&encode(&rows,"json").unwrap()).unwrap();
        assert_eq!(data["periods"][0]["count"],0);
        assert!(data["periods"][0]["rx"].is_null());
        let raw=String::from_utf8(pdf(&rows)).unwrap();
        assert!(raw.ends_with("%%EOF\n"));
        let start=raw.split("startxref\n").last().unwrap().lines().next().unwrap().parse::<usize>().unwrap();
        assert!(raw[start..].starts_with("xref\n"));
        for (index,line) in raw[start..].lines().skip(3).take(7).enumerate(){
            let offset=line[..10].parse::<usize>().unwrap();
            assert!(raw[offset..].starts_with(&format!("{} 0 obj",index+1)));
        }
    }
}
