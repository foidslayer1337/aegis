use aegis::Collector;
use std::{time::{Duration,Instant},thread::sleep};

fn main() {
    let output=std::env::args().nth(1);
    // Keep a known TCP connection in the real inventory used by the browser test.
    let loopback = output.as_ref().map(|_| {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let client = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (server, _) = listener.accept().unwrap();
        (client, server)
    });
    let mut collector=Collector::new().expect("collector");
    let mut report_points=Vec::new();
    let mut volume=aegis::reports::Volume::default();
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
        if output.is_some(){
            volume.update(sample.point.at,&sample.adapters,i==0);
            report_points.push(sample.point.clone());
        }
        if i==10 {
            if let Some(path)=output.as_ref() {
                let local = loopback.as_ref().unwrap().0.local_addr().unwrap().to_string();
                let observed = sample.sockets.iter().find(|socket| socket.local == local
                    && socket.protocol == "TCP" && socket.state == "ESTABLISHED")
                    .and_then(|socket| socket.observed_ms);
                assert!(observed.is_some_and(|ms| ms >= 1000), "loopback observation: {observed:?}");
                let remotes=sample.sockets.iter().filter(|s|s.state=="ESTABLISHED")
                    .filter_map(|s|s.remote.clone()).take(4096).collect();
                let countries=aegis::geo::lookup(remotes).unwrap();
                std::fs::write("countries.local.json",serde_json::to_vec(&countries).unwrap()).unwrap();
                let ip_inputs = ["1.1.1.1", "2606:4700:4700::1111", "192.168.1.1", "example.test"];
                let ip_lookups = ip_inputs.into_iter()
                    .chain(sample.sockets.iter().filter_map(|socket| socket.remote.as_deref()).take(4096))
                    .map(|input| (input, aegis::geo::inspect(input)))
                    .collect::<std::collections::BTreeMap<_, _>>();
                std::fs::write("ip-lookups.local.json",serde_json::to_vec(&ip_lookups).unwrap()).unwrap();
                let snapshot=aegis::activity::capture(&sample);
                std::fs::write("activity.local.json",serde_json::to_vec(&snapshot).unwrap()).unwrap();
                std::fs::write(path,encoded).expect("write local UI test input");
            }
        } else {sleep(Duration::from_secs(2));}
    }
    // Real data only. This local file is read by the UI test, never included in release packages.
    if output.is_some() {
        let mut history=aegis::history::History::open(rusqlite::Connection::open_in_memory().unwrap()).unwrap();
        let latest=report_points.last().unwrap();
        history.configure(30,latest.at).unwrap();
        history.volume=volume;
        history.save(latest,30).unwrap();
        let start=latest.at/86_400_000*86_400_000;
        let slots:Vec<_>=(0..24).map(|h|aegis::reports::Slot{
            start:start+h*3_600_000,end:start+(h+1)*3_600_000,offset:0
        }).collect();
        let bins=history.report(&slots).unwrap();
        assert_eq!(bins.iter().map(|b|b.count).sum::<i64>(),1);
        for kind in ["pdf","csv","json"]{
            let bytes=aegis::documents::encode(&bins,kind).unwrap();
            assert!(!bytes.is_empty());
            std::fs::write(format!("report.local.{kind}"),bytes).expect("report fixture");
        }
        println!("REPORT: 24 slots, one real sample, CSV/JSON/PDF generated");
        let audit = aegis::checks::audit().expect("checks");
        for kind in ["pdf","csv","json"]{
            let report = aegis::documents::encode_audit(&audit, kind).unwrap();
            std::fs::write(format!("audit.local.{kind}"), report).expect("audit fixture");
        }
        let dns = aegis::checks::dns().expect("dns");
        println!("CHECKS: {} available of {}, {} resolver entries", audit.checks.iter()
            .filter(|c|c.value.is_some()).count(),audit.checks.len(),dns.servers.len());
        let data = serde_json::json!({"read_checks":audit,"read_dns":dns});
        std::fs::write("checks.local.json",serde_json::to_vec(&data).unwrap()).expect("checks fixture");
    }
    println!("Collector only, 10 intervals at 2 s. Mean CPU {:.3}%, peak RSS {:.2} MiB, mean sample including JSON {:.2} ms",
        cpu/10.,max_rss as f64/1048576.,wall*100.);
}
