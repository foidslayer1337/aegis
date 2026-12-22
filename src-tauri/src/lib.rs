pub mod event_archive;
pub mod backup;
pub mod inventory;
pub mod host_names;
pub mod device_history;
pub mod reverse_name;
pub mod analyst;
pub mod geo;
pub mod activity;
pub mod reports;
pub mod documents;
pub mod core;
mod app_traffic;
pub mod window_close;
#[cfg(feature = "desktop")]
pub mod notices;
pub mod checks;
mod gpu;
pub mod lan;
pub mod history;
mod rate;
mod sockets;

use gpu::Gpu;
use history::Point;
use rate::Meter;
use serde::Serialize;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use sysinfo::{System, Disks, Components, Networks, ProcessRefreshKind, ProcessesToUpdate};

pub fn epoch()->i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64
}

#[derive(Serialize,Clone)]
pub struct Process {
    pub pid:u32,
    pub name:String,
    pub memory:u64,
    pub cpu:Option<f64>,
    pub started:u64,
}
#[derive(Serialize,Clone)]
pub struct Interface {
    pub name:String,
    pub ips:Vec<String>,
    pub received:u64,
    pub sent:u64,
    pub rates:Option<rate::Rates>,
}
#[derive(Serialize,Clone)]
pub struct Snapshot {
    pub point:Point,
    pub lan:lan::Lan,
    pub model:String,
    pub cores:usize,
    pub os:String,
    pub uptime:Option<u64>,
    pub memory:u64,
    pub used:u64,
    pub disks:Vec<(String,u64,u64)>,
    pub sensors:Vec<(String,f32)>,
    pub processes:Vec<Process>,
    pub adapters:Vec<Interface>,
    pub sockets:Vec<sockets::Socket>,
    pub errors:Vec<String>,
    pub inventory_at:i64,
    pub app_traffic: app_traffic::Frame,
}
struct Inventory {
    sampled: Instant,
    at: i64,
    processes: Vec<Process>,
    tables: sockets::Tables,
    app_traffic: app_traffic::Frame,
}

pub struct Collector {
    system:System,
    networks:Result<Networks,String>,
    disks:Result<Disks,String>,
    sensors:Result<Components,String>,
    refreshed:Option<Instant>,
    gpu:Gpu,
    meter:Meter,
    lan:Option<(Instant, lan::Lan)>,
    os:String,
    last:Option<Instant>,
    inventory:Option<Inventory>,
    tcp_observation:sockets::TcpObservation,
    #[cfg(target_os = "linux")]
    app_traffic: app_traffic::Monitor,
}

impl Collector {
    pub fn has_recent_neighbor(&self, adapter:&str, address:std::net::IpAddr)->bool{
        self.lan.as_ref().is_some_and(|(read,lan)|reverse_name::listed(lan,read.elapsed(),adapter,address))
    }

    pub fn new()->Result<Self,String>{
        let mut system=System::new().map_err(|e|e.to_string())?;
        system.refresh_cpu_all();
        Ok(Self {
            system,
            networks:Networks::new().map_err(|e|e.to_string()),
            disks:Disks::new().map_err(|e|e.to_string()),
            sensors:Components::new().map_err(|e|e.to_string()),
            refreshed:None, lan:None, gpu:Gpu::new(),meter:Meter::default(),
            os:System::long_os_version().unwrap_or_else(|_|std::env::consts::OS.to_string()),
            last:None, inventory:None,tcp_observation:sockets::TcpObservation::default(),
            #[cfg(target_os = "linux")]
            app_traffic: app_traffic::Monitor::default(),
        })
    }

    pub fn sample(&mut self, reset:bool)->Snapshot {
        self.sample_with_profile(reset,false)
    }

    pub fn sample_with_profile(&mut self, reset:bool, eco:bool)->Snapshot {
        let start=Instant::now();
        let ready=!reset && self.last.is_some_and(|t|(0.25..30.).contains(&start.duration_since(t).as_secs_f64()));
        self.last=Some(start);
        if !ready {self.meter=Meter::default();}
        let sys=&mut self.system;
        sys.refresh_memory();
        sys.refresh_cpu_usage();
        let cores=sys.cpus().len();
        let refresh=reset || !eco || self.inventory.as_ref()
            .is_none_or(|inventory|inventory.sampled.elapsed().as_secs()>=14);
        if refresh {
            sys.refresh_processes_specifics(ProcessesToUpdate::All,true,
                ProcessRefreshKind::nothing().with_memory().with_cpu());
            let mut rows:Vec<_>=sys.processes().iter().filter(|(pid,_)|pid.as_u32()!=0).map(|(pid,p)|Process{
                pid:pid.as_u32(),name:p.name().to_string_lossy().into_owned(),memory:p.memory(),
                cpu:(ready&&cores>0).then(||(f64::from(p.cpu_usage())/cores as f64).clamp(0.,100.)),
                started:p.start_time(),
            }).collect();
            rows.sort_unstable_by_key(|p|std::cmp::Reverse(p.memory));
            let mut tables=sockets::read();
            let at=epoch();
            self.tcp_observation.update(&mut tables,Instant::now(),at,reset,|pid|{
                sys.process(sysinfo::Pid::from_u32(pid)).map(|process|process.start_time()).filter(|at|*at>0)
            });
            #[cfg(target_os = "linux")]
            let app_traffic=self.app_traffic.read(&tables,&rows,at,reset);
            #[cfg(not(target_os = "linux"))]
            let app_traffic=app_traffic::Frame::empty("unsupported",at);
            self.inventory=Some(Inventory{sampled:start,at,processes:rows,tables,app_traffic});
        }
        let inventory=self.inventory.as_ref().expect("inventory refresh");
        let mut errors=vec![];
        let mut adapters=vec![];
        match &mut self.networks {
            Ok(nets)=>{
                nets.refresh(true);
                for (name,data) in nets.iter() {
                    let name=name.to_string_lossy().into_owned();
                    let ips=data.ip_networks();
                    if name=="lo" || name.starts_with("Loopback Pseudo-Interface") ||
                        (!ips.is_empty() && ips.iter().all(|i|i.addr.is_loopback())) { continue; }
                    adapters.push(Interface{name:name.clone(),ips:ips.iter().map(|ip|ip.addr.to_string()).collect(),
                        received:data.total_received(),sent:data.total_transmitted(),rates:None});
                }
                adapters.sort_unstable_by(|a,b|a.name.cmp(&b.name));
                let rates=self.meter.tick(Instant::now(),adapters.iter().map(|a|(a.name.clone(),(a.received,a.sent))).collect());
                for a in &mut adapters {a.rates=rates.get(&a.name).copied();}
            },
            Err(e)=>errors.push(format!("Network: {e}")),
        }
        let totals=if adapters.is_empty(){None}else{
            adapters.iter().try_fold((0.,0.),|(rx,tx),a|a.rates.map(|(x,y)|(rx+x,tx+y)))
        };
        let slow=self.refreshed.is_none_or(|t|t.elapsed().as_secs()>=30);
        if slow {self.refreshed=Some(start);}
        let mut disks=vec![];
        match &mut self.disks {
            Ok(d)=>{
                if slow {d.refresh(true);}
                disks.extend(d.iter().filter(|v|v.total_space()>0).map(|v|
                    (v.mount_point().to_string_lossy().into_owned(),v.total_space(),v.available_space())));
            },
            Err(e)=>errors.push(format!("Disk: {e}")),
        }
        let mut sensors=vec![];
        match &mut self.sensors {
            Ok(c)=>{
                if slow {c.refresh(true);}
                for sensor in c.iter() {
                    if let Some(t)=sensor.temperature().filter(|t|t.is_finite()){
                        sensors.push((sensor.label().to_string(),t));
                    }
                }
            },
            Err(e)=>errors.push(format!("Sensors: {e}")),
        }
        let tables=&inventory.tables;
        let established=tables.tcp_complete()
            .then(||tables.sockets.iter().filter(|s|s.state=="ESTABLISHED").count());
        errors.extend(tables.errors.iter().cloned());
        let memory=sys.total_memory();
        let used=sys.used_memory();
        let gpu=self.gpu.usage().filter(|_|ready);
        let point=Point{
            at:epoch(),cpu:(ready&&cores>0).then(||f64::from(sys.global_cpu_usage()).clamp(0.,100.)),
            ram:(memory>0).then(||100.*used as f64/memory as f64),
            gpu,down:totals.map(|t|t.0),up:totals.map(|t|t.1),established,
        };
        // Keep OS table snapshots separate from per-frame traffic counters.
        let cache = self.lan.get_or_insert_with(|| (start, lan::Lan::read()));
        if cache.0.elapsed().as_secs() >= 15 {
            *cache = (start, lan::Lan::read());
        }
        Snapshot{
            lan:cache.1.clone(),
            point,os:self.os.clone(),cores,model:sys.cpus().first().map(|c|c.brand().to_string()).unwrap_or_default(),
            uptime:System::uptime().ok(),memory,used,disks,sensors,processes:inventory.processes.clone(),adapters,
            sockets:tables.sockets.clone(),errors,inventory_at:inventory.at,
            app_traffic:inventory.app_traffic.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn eco_keeps_the_same_inventory_until_a_refresh() {
        let listener=std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let client=std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (_peer,_)=listener.accept().unwrap();
        let local=client.local_addr().unwrap().to_string();
        let observed=|sample:&Snapshot| {
            sample.sockets.iter().find(|socket|socket.local==local && socket.protocol=="TCP")
                .and_then(|socket|socket.observed_ms)
        };
        let mut collector=Collector::new().unwrap();
        let a=collector.sample_with_profile(false,true);
        assert_eq!(observed(&a),Some(0));
        std::thread::sleep(std::time::Duration::from_millis(300));
        let b=collector.sample_with_profile(false,true);
        assert!(b.point.at > a.point.at);
        assert_eq!(b.inventory_at,a.inventory_at);
        assert_eq!(observed(&b),observed(&a));
        let c=collector.sample_with_profile(true,true);
        assert!(c.inventory_at > a.inventory_at);
        assert!(c.point.cpu.is_none());
        assert_eq!(observed(&c),Some(0));
    }
    #[test] fn two_real_samples() {
        let mut collector=Collector::new().unwrap();
        let first=collector.sample(false);
        assert!(first.point.cpu.is_none() && first.point.down.is_none());
        std::thread::sleep(std::time::Duration::from_millis(1100));
        let second=collector.sample(false);
        assert_eq!(first.lan.at,second.lan.at);
        assert!(second.point.cpu.is_some_and(|n|(0.0..=100.0).contains(&n)));
        assert!(second.point.ram.is_some_and(|n|(0.0..=100.0).contains(&n)));
        assert!(second.processes.iter().any(|p|p.pid==std::process::id()));
        assert!(second.adapters.iter().any(|a|a.rates.is_some()));
        assert!(collector.sample(true).point.cpu.is_none());
    }
}
