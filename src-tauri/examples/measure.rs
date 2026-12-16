use aegis::Collector;
use std::{time::{Duration,Instant},thread::sleep};

fn main() {
    let output=std::env::args().nth(1);
    let mut collector=Collector::new().expect("collector");
    let mut cpu=0.;
    let mut max_rss=0;
    let mut wall=0.;
    for i in 0..=10 {
        let start=Instant::now();
        let sample=collector.sample(false);
        let encoded=serde_json::to_vec(&sample).unwrap();
        let process=sample.processes.iter().find(|p|p.pid==std::process::id()).unwrap();
        if i>0 {
            wall+=start.elapsed().as_secs_f64();
            cpu+=process.cpu.expect("CPU");
            max_rss=max_rss.max(process.memory);
        }
        if i==10 {
            if let Some(path)=output.as_ref() {
                std::fs::write(path,encoded).expect("write local UI test input");
            }
        } else {sleep(Duration::from_secs(2));}
    }
    // Real data only. This local file is read by the UI test, never included in release packages.
    if output.is_some() {
        let audit = aegis::checks::audit().expect("checks");
        let dns = aegis::checks::dns().expect("dns");
        println!("CHECKS: {} available of {}, {} resolver entries", audit.checks.iter()
            .filter(|c|c.value.is_some()).count(),audit.checks.len(),dns.servers.len());
        let data = serde_json::json!({"read_checks":audit,"read_dns":dns});
        std::fs::write("checks.local.json",serde_json::to_vec(&data).unwrap()).expect("checks fixture");
    }
    println!("Collector only, 10 intervals at 2 s. Mean CPU {:.3}%, peak RSS {:.2} MiB, mean sample including JSON {:.2} ms",
        cpu/10.,max_rss as f64/1048576.,wall*100.);
}
