#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use aegis::{epoch, history::{History,Point}, Collector, Snapshot};
use rusqlite::Connection;
use aegis::reports::{Slot,Bucket,Comparison};
use aegis::event_archive::Archive;
use aegis::activity::{Context as Minute,Usage};
use aegis::device_history::{Bucket as DeviceBucket, Page as DevicePage, Settings as DeviceSettings};
use serde::Serialize;
use std::{io::Write, path::PathBuf, sync::mpsc::{self,SyncSender}, time::Duration};
use tauri::Manager;

type Answer<T> = Result<T, String>;
type Reply<T> = SyncSender<Answer<T>>;
#[derive(Serialize)]
struct Frame {
    sample:Snapshot,
    retention:Option<u8>,
    archive_enabled:bool,
}
enum Task {
    Read(bool,bool,Reply<Frame>),
    History(i64,i64,Reply<Vec<Point>>),
    Archive(i64,i64,Reply<Archive>),
    SetArchive(bool,Reply<()>),
    RecordArchive(i64,[u32;8],Reply<()>),
    Configure(u8,Reply<()>),
    Report(Vec<Slot>,Reply<Vec<Bucket>>),
    CompareReports(Vec<Slot>,Vec<Slot>,Reply<Comparison>),
    Usage(Reply<Usage>),
    Details(bool,Reply<Usage>),
    Minute(i64,Reply<Option<Minute>>),
    DeviceSettings(Reply<DeviceSettings>),
    ConfigureDevices(u8,bool,Reply<DeviceSettings>),
    ListDevices(String,u32,Reply<DevicePage>),
    DeviceTimeline(String,String,Reply<Vec<DeviceBucket>>),
    DeviceHistoryCsv(Reply<Vec<u8>>),
    RecentNeighbor(String,std::net::IpAddr,Reply<bool>),
}
struct Worker(SyncSender<Task>);

fn open_store(path:Answer<PathBuf>)->Answer<History>{
    let dir=path?;
    std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
    let conn=Connection::open(dir.join("metrics.sqlite3")).map_err(|e|e.to_string())?;
    let mut store=History::open(conn).map_err(|e|e.to_string())?;
    let days=store.retention().map_err(|e|e.to_string())?;
    if !matches!(days,0|1|7|30){return Err("Invalid retention setting".into());}
    store.prune(epoch(),days).map_err(|e|e.to_string())?;
    Ok(store)
}

// Keep PDH handles, the SQLite connection and all previous counters on one thread.
fn worker(path:Answer<PathBuf>)->std::io::Result<Worker>{
    let (tx,rx)=mpsc::sync_channel(4);
    std::thread::Builder::new().name("aegis-sampler".into()).spawn(move||{
        let mut source=Collector::new();
        let mut store=open_store(path);
        while let Ok(task)=rx.recv() {
            match task {
                Task::Read(reset,eco,reply)=>{
                    let result=source.as_mut().map_err(|e|e.clone()).map(|source|{
                        let mut sample=source.sample_with_profile(reset,eco);
                        if let Ok(db)=&mut store {
                            if let Err(e)=db.capture_devices(&sample.lan,epoch()){
                                sample.errors.push(format!("Device history: {e}"));
                            }
                        }
                        let retention=match &mut store {
                            Ok(db)=>match db.retention(){
                                Ok(days)=>{
                                    if days>0 {
                                        db.volume.update(sample.point.at,&sample.adapters,reset);
                                    }
                                    if !reset && days>0 {
                                        if let Err(e)=db.save_frame(&sample,days){
                                            sample.errors.push(format!("SQLite: {e}"));
                                        }
                                    }
                                    Some(days)
                                }
                                Err(e)=>{sample.errors.push(format!("SQLite: {e}"));None}
                            },
                            Err(e)=>{sample.errors.push(format!("SQLite: {e}"));None}
                        };
                        let archive_enabled = match &store {
                            Ok(db) if retention.is_some_and(|days| days>0) => {
                                match db.archive_enabled(){
                                    Ok(enabled)=>enabled,
                                    Err(e)=>{sample.errors.push(format!("Event archive: {e}"));false}
                                }
                            },
                            _=>false,
                        };
                        Frame{sample,retention,archive_enabled}
                    });
                    let _=reply.send(result);
                }
                Task::History(from,until,reply)=>{
                    let _=reply.send(store.as_ref().map_err(Clone::clone)
                        .and_then(|db|db.list(from,until).map_err(|e|e.to_string())));
                }
                Task::Archive(from,until,reply)=>{
                    let _=reply.send(store.as_ref().map_err(Clone::clone)
                        .and_then(|db|db.archive(from,until,epoch()).map_err(|e|e.to_string())));
                }
                Task::SetArchive(enabled,reply)=>{
                    let _=reply.send(store.as_mut().map_err(|e|e.clone())
                        .and_then(|db|db.set_archive(enabled,epoch()).map_err(|e|e.to_string())));
                }
                Task::RecordArchive(at,counts,reply)=>{
                    let _=reply.send(store.as_mut().map_err(|e|e.clone())
                        .and_then(|db|db.record_archive(at,counts,epoch()).map_err(|e|e.to_string())));
                }
                Task::Usage(reply)=>{
                    let _=reply.send(store.as_ref().map_err(Clone::clone)
                        .and_then(|db|db.usage(epoch()).map_err(|e|e.to_string())));
                }
                Task::Minute(at,reply)=>{
                    let _=reply.send(store.as_ref().map_err(Clone::clone)
                        .and_then(|db|db.read_context(at,epoch()).map_err(|e|e.to_string())));
                }
                Task::Details(enabled,reply)=>{
                    let _=reply.send(store.as_mut().map_err(|e|e.clone())
                        .and_then(|db|db.set_details(enabled,epoch()).map_err(|e|e.to_string())));
                }
                Task::DeviceSettings(reply)=>{
                    let _=reply.send(store.as_ref().map_err(Clone::clone)
                        .and_then(|db|db.device_history_settings(epoch()).map_err(|e|e.to_string())));
                }
                Task::ConfigureDevices(days,clear,reply)=>{
                    let _=reply.send(store.as_mut().map_err(|e|e.clone())
                        .and_then(|db|db.configure_devices(days,clear,epoch()).map_err(|e|e.to_string())));
                }
                Task::ListDevices(query,page,reply)=>{
                    let _=reply.send(store.as_ref().map_err(Clone::clone)
                        .and_then(|db|db.list_devices(&query,page,epoch()).map_err(|e|e.to_string())));
                }
                Task::DeviceTimeline(adapter,mac,reply)=>{
                    let _=reply.send(store.as_ref().map_err(Clone::clone)
                        .and_then(|db|db.device_timeline(&adapter,&mac,epoch()).map_err(|e|e.to_string())));
                }
                Task::DeviceHistoryCsv(reply)=>{
                    let _=reply.send(store.as_ref().map_err(Clone::clone)
                        .and_then(|db|db.device_history_csv(epoch()).map_err(|e|e.to_string())));
                }
                Task::RecentNeighbor(adapter,address,reply)=>{
                    let _=reply.send(source.as_ref().map_err(Clone::clone)
                        .map(|collector|collector.has_recent_neighbor(&adapter,address)));
                }
                Task::Report(slots,reply)=>{
                    let _=reply.send(store.as_ref().map_err(Clone::clone)
                        .and_then(|db|db.report(&slots).map_err(|e|e.to_string())));
                }
                Task::CompareReports(current,previous,reply)=>{
                    let _=reply.send(store.as_mut().map_err(|e|e.clone())
                        .and_then(|db|db.compare_reports(&current,&previous).map_err(|e|e.to_string())));
                }
                Task::Configure(days,reply)=>{
                    let _=reply.send(store.as_mut().map_err(|e|e.clone())
                        .and_then(|db|db.configure(days,epoch()).map_err(|e|e.to_string())));
                }
            }
        }
    })?;
    Ok(Worker(tx))
}
async fn ask<T:Send+'static>(state:&Worker,task:impl FnOnce(Reply<T>)->Task)->Answer<T>{
    let (tx,rx)=mpsc::sync_channel(1);
    state.0.try_send(task(tx)).map_err(|e|e.to_string())?;
    tauri::async_runtime::spawn_blocking(move||rx.recv_timeout(Duration::from_secs(20)))
        .await.map_err(|e|e.to_string())?.map_err(|e|e.to_string())?
}
#[tauri::command]
async fn poll(state:tauri::State<'_,Worker>,reset:bool,eco:bool)->Answer<Frame>{
    ask(&state,|r|Task::Read(reset,eco,r)).await
}
#[tauri::command]
async fn history(state:tauri::State<'_,Worker>,from:i64,until:i64)->Answer<Vec<Point>>{
    if from<0 || until<=from || until-from>90_000_000{return Err("Invalid date range".into());}
    ask(&state,|r|Task::History(from,until,r)).await
}
#[tauri::command]
async fn read_event_archive(state:tauri::State<'_,Worker>,from:i64,until:i64)->Answer<Archive>{
    if from<0 || until<=from || until-from>90_000_000{return Err("Invalid date range".into());}
    ask(&state,|r|Task::Archive(from,until,r)).await
}
#[tauri::command]
async fn export_event_archive(app:tauri::AppHandle,state:tauri::State<'_,Worker>,from:i64,until:i64)->Answer<String>{
    let data=read_event_archive(state,from,until).await?;
    if data.entries.is_empty(){return Err("No archived events in this range".into());}
    download(app,format!("AEGIS-events-{}.csv",epoch()),aegis::event_archive::csv(&data)).await
}
#[tauri::command]
async fn set_event_archive(state:tauri::State<'_,Worker>,enabled:bool)->Answer<()>{
    ask(&state,|r|Task::SetArchive(enabled,r)).await
}
#[tauri::command]
async fn record_event_archive(state:tauri::State<'_,Worker>,at:i64,counts:[u32;8])->Answer<()>{
    ask(&state,|r|Task::RecordArchive(at,counts,r)).await
}
#[tauri::command]
async fn context_usage(state:tauri::State<'_,Worker>)->Answer<Usage>{
    ask(&state,Task::Usage).await
}
#[tauri::command]
async fn set_context(state:tauri::State<'_,Worker>,enabled:bool)->Answer<Usage>{
    ask(&state,|r|Task::Details(enabled,r)).await
}
#[tauri::command]
async fn read_context(state:tauri::State<'_,Worker>,at:i64)->Answer<Option<Minute>>{
    if at<0{return Err("Invalid time".into())}
    ask(&state,|r|Task::Minute(at,r)).await
}
#[tauri::command]
async fn report(state:tauri::State<'_,Worker>,slots:Vec<Slot>)->Answer<Vec<Bucket>> {
    if !Slot::valid(&slots) {return Err("Invalid time window".into());}
    ask(&state,|r|Task::Report(slots,r)).await
}

#[tauri::command]
async fn compare_reports(state:tauri::State<'_,Worker>,current:Vec<Slot>,previous:Vec<Slot>)->Answer<Comparison>{
    if !Slot::valid_pair(&current,&previous){return Err("Invalid comparison windows".into());}
    ask(&state,|r|Task::CompareReports(current,previous,r)).await
}

#[tauri::command]
async fn export_comparison(app:tauri::AppHandle,state:tauri::State<'_,Worker>,current:Vec<Slot>,previous:Vec<Slot>)->Answer<String>{
    let report=compare_reports(state,current,previous).await?;
    if report.current.iter().chain(&report.previous).all(|row|row.count==0){
        return Err("No recorded samples".into());
    }
    download(app,format!("AEGIS-comparison-{}.csv",epoch()),aegis::documents::comparison_csv(&report)).await
}

#[tauri::command]
async fn export_report(app:tauri::AppHandle,state:tauri::State<'_,Worker>,slots:Vec<Slot>,format:String)->Answer<String>{
    if !matches!(format.as_str(),"csv"|"json"|"pdf"){return Err("Unknown format".into());}
    let data=report(state,slots).await?;
    if data.iter().all(|r|r.count==0){return Err("No recorded samples".into());}
    let bytes=aegis::documents::encode(&data,&format)?;
    download(app,format!("AEGIS-report-{}.{}",epoch(),format),bytes).await
}
#[tauri::command]
async fn configure(state:tauri::State<'_,Worker>,days:u8)->Answer<()>{
    ask(&state,|r|Task::Configure(days,r)).await
}
fn number(n:Option<f64>)->String{n.map(|v|format!("{v:.3}")).unwrap_or_default()}
#[tauri::command]
async fn export(app:tauri::AppHandle,points:Vec<Point>)->Answer<String>{
    if points.is_empty() || points.len()>1500 {return Err("Invalid export size".into());}
    let path=app.path().download_dir().map_err(|e|e.to_string())?
        .join(format!("AEGIS-{}.csv",epoch()));
    tauri::async_runtime::spawn_blocking(move||->std::io::Result<String>{
        let mut options=std::fs::OpenOptions::new();
        options.create_new(true).write(true);
        #[cfg(unix)] {use std::os::unix::fs::OpenOptionsExt; options.mode(0o600);}
        let mut file=std::io::BufWriter::new(options.open(&path)?);
        writeln!(file,"unix_ms,cpu_pct,ram_pct,gpu_pct,rx_bytes_s,tx_bytes_s,established_tcp")?;
        for p in points {
            writeln!(file,"{},{},{},{},{},{},{}",p.at,number(p.cpu),number(p.ram),number(p.gpu),number(p.down),number(p.up),
                p.established.map(|n|n.to_string()).unwrap_or_default())?;
        }
        file.flush()?;
        Ok(path.display().to_string())
    }).await.map_err(|e|e.to_string())?.map_err(|e|e.to_string())
}

// Slow system queries are on-demand, bounded to one at a time and independent of sampling.
static QUERY_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
struct QueryGuard;
impl Drop for QueryGuard {
    fn drop(&mut self) {
        QUERY_BUSY.store(false, std::sync::atomic::Ordering::Release);
    }
}
async fn one_shot<T: Send + 'static>(query: impl FnOnce() -> Answer<T> + Send + 'static) -> Answer<T> {
    use std::sync::atomic::Ordering;
    QUERY_BUSY.compare_exchange(false,true,Ordering::Acquire,Ordering::Relaxed)
        .map_err(|_|"query-busy")?;
    let guard = QueryGuard;
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        query()
    }).await.map_err(|_|"query-error".to_string())?
}
#[derive(Default)]
struct LastAudit(std::sync::Mutex<Option<aegis::checks::Audit>>);

#[tauri::command]
async fn read_checks(state: tauri::State<'_,LastAudit>) -> Answer<aegis::checks::Audit> {
    let result = one_shot(aegis::checks::audit).await;
    *state.0.lock().map_err(|_| "Audit state unavailable")? = result.as_ref().ok().cloned();
    result
}

#[tauri::command]
fn clear_checks(state: tauri::State<'_,LastAudit>) -> Answer<()> {
    *state.0.lock().map_err(|_| "Audit state unavailable")? = None;
    Ok(())
}

#[tauri::command]
async fn export_audit(app: tauri::AppHandle, state: tauri::State<'_,LastAudit>, at: i64, format: String) -> Answer<String> {
    let data = state.0.lock().map_err(|_| "Audit state unavailable")?
        .as_ref().filter(|a| a.at == at).cloned().ok_or("Refresh the audit before exporting")?;
    let bytes = aegis::documents::encode_audit(&data, &format)?;
    download(app, format!("AEGIS-audit-{}.{}", epoch(), format), bytes).await
}
#[tauri::command]
async fn read_dns() -> Answer<aegis::checks::Dns> {
    one_shot(aegis::checks::dns).await
}

fn build_tray(app: &tauri::AppHandle, enabled: bool, english: bool) -> tauri::Result<()> {
    use tauri::{menu::{Menu,MenuItem},tray::TrayIconBuilder};
    const ID:&str = "aegis-status";
    let existing = app.tray_by_id(ID);
    if !enabled {
        if let Some(icon) = existing { icon.set_visible(false)?; }
        return Ok(());
    }
    let show = MenuItem::with_id(app, "aegis-show", if english {"Open AEGIS"} else {"Pokaż AEGIS"}, true, None::<&str>)?;
    let label = match (cfg!(windows), english) {
        (true,true) => "Hide to tray", (true,false) => "Ukryj w zasobniku",
        (_,true) => "Minimize", (_,false) => "Minimalizuj",
    };
    let hide = MenuItem::with_id(app, "aegis-hide", label, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "aegis-quit", if english {"Quit"} else {"Zakończ"}, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show,&hide,&quit])?;
    if let Some(icon) = existing {
        icon.set_menu(Some(menu))?;
        icon.set_visible(true)?;
    } else {
        let mut builder = TrayIconBuilder::with_id(ID).menu(&menu).tooltip("AEGIS");
        if let Some(icon) = app.default_window_icon() { builder = builder.icon(icon.clone()); }
        builder.on_menu_event(|app,event| {
            let Some(window) = app.get_webview_window("main") else { return };
            match event.id.as_ref() {
                "aegis-show" => {
                    let _ = window.show();
                    let _ = window.unminimize();
                    let _ = window.set_focus();
                },
                "aegis-hide" => {
                    // Linux desktops can lack indicator support. Keep the task switcher available.
                    #[cfg(windows)] let _ = window.hide();
                    #[cfg(not(windows))] let _ = window.minimize();
                },
                "aegis-quit" => app.exit(0),
                _ => {}
            }
        }).build(app)?;
    }
    Ok(())
}

#[tauri::command]
fn set_tray(app: tauri::AppHandle, enabled: bool, english: bool) -> Answer<()> {
    build_tray(&app,enabled,english).map_err(|e|e.to_string())
}

#[tauri::command]
async fn notify_local(_window:tauri::WebviewWindow, english:bool, test:bool) -> Answer<()> {
    #[cfg(windows)]
    let owner=_window.hwnd().map_err(|_|"owner-window")?.0 as isize;
    #[cfg(not(windows))]
    let owner=0isize;
    tauri::async_runtime::spawn_blocking(move||aegis::notices::send(owner,english,test))
        .await.map_err(|_|"notification-worker".to_owned())?
}

#[tauri::command]
fn start_eco()->bool{
    std::env::args_os().skip(1).any(|arg|arg=="--eco")
}

#[tauri::command]
fn smoke_ticks(eco: bool) -> Option<usize> {
    if std::env::var("AEGIS_SMOKE_TEST").as_deref()!=Ok("1"){return None;}
    Some(std::env::var("AEGIS_SMOKE_TICKS").ok().and_then(|n| n.parse().ok())
        .filter(|n| (8..=150).contains(n)).unwrap_or(if eco {8}else{16}))
}

#[tauri::command]
fn rendered(app:tauri::AppHandle){
    // CI launches the release binary with this flag. Only the rendered UI signals success.
    if std::env::var("AEGIS_SMOKE_TEST").as_deref()==Ok("1"){
        let test = build_tray(&app,true,false)
            .and_then(|_|build_tray(&app,true,true))
            .and_then(|_|build_tray(&app,false,true));
        if let Err(e) = test { eprintln!("Tray test failed: {e}"); app.exit(1); }
        else { app.exit(0); }
    }
}

#[tauri::command]
fn locate(remotes:Vec<String>)->Answer<std::collections::BTreeMap<String,&'static str>>{
    aegis::geo::lookup(remotes)
}

#[tauri::command]
fn inspect_ip(input: String) -> Answer<aegis::geo::IpInfo> {
    aegis::geo::inspect(&input).map_err(str::to_owned)
}

// Write only application-defined files under the OS Downloads folder.
async fn download(app: tauri::AppHandle, name: String, bytes: Vec<u8>) -> Answer<String> {
    let path=app.path().download_dir().map_err(|e|e.to_string())?.join(name);
    tauri::async_runtime::spawn_blocking(move || -> Answer<String> {
        let mut options = std::fs::OpenOptions::new();
        options.create_new(true).write(true);
        #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
        let mut file = options.open(&path).map_err(|err| err.to_string())?;
        if let Err(err) = file.write_all(&bytes).and_then(|_| file.sync_all()) {
            drop(file);
            let _ = std::fs::remove_file(&path);
            return Err(err.to_string());
        }
        Ok(path.display().to_string())
    }).await.map_err(|err| err.to_string())?
}

#[tauri::command]
async fn export_settings(app: tauri::AppHandle, backup: serde_json::Value) -> Answer<String> {
    let bytes = aegis::backup::prepare(backup)?;
    download(app, format!("AEGIS-settings-{}.json", epoch()), bytes).await
}

#[tauri::command]
async fn export_inventory(app: tauri::AppHandle, view: aegis::inventory::Inventory) -> Answer<String> {
    let bytes = aegis::inventory::prepare(view)?;
    download(app, format!("AEGIS-inventory-{}.json", epoch()), bytes).await
}

#[tauri::command]
async fn read_host_names(addresses: Vec<std::net::IpAddr>) -> Answer<aegis::host_names::HostNames> {
    one_shot(move || aegis::host_names::read(&addresses)).await
}

static RESOLVER_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
struct ResolverGuard;
impl Drop for ResolverGuard {
    fn drop(&mut self) {
        RESOLVER_BUSY.store(false,std::sync::atomic::Ordering::Release);
    }
}

#[tauri::command]
async fn resolve_device_name(state:tauri::State<'_,Worker>, adapter:String, address:std::net::IpAddr)
    -> Answer<aegis::reverse_name::ResultView> {
    use std::sync::atomic::Ordering;
    if adapter.is_empty() || adapter.len()>1024 || !aegis::reverse_name::supported(address) {
        return Err("unsupported-neighbor-address".into());
    }
    if !ask(&state,|r|Task::RecentNeighbor(adapter,address,r)).await? {
        return Err("no-recent-neighbor-reading".into());
    }
    RESOLVER_BUSY.compare_exchange(false,true,Ordering::Acquire,Ordering::Relaxed)
        .map_err(|_|"resolver-busy")?;
    let guard=ResolverGuard;
    let (tx,rx)=mpsc::sync_channel(1);
    let _resolver=tauri::async_runtime::spawn_blocking(move||{
        let _guard=guard;
        let _=tx.send(aegis::reverse_name::read(address));
    });
    tauri::async_runtime::spawn_blocking(move||match rx.recv_timeout(Duration::from_secs(8)){
        Ok(result)=>Ok(result),
        Err(mpsc::RecvTimeoutError::Timeout)=>Ok(aegis::reverse_name::ResultView::timed_out(address)),
        Err(mpsc::RecvTimeoutError::Disconnected)=>Err("resolver-worker".to_owned()),
    }).await.map_err(|_|"resolver-worker".to_owned())?
}

#[tauri::command]
async fn device_history_settings(state: tauri::State<'_,Worker>) -> Answer<DeviceSettings> {
    ask(&state,Task::DeviceSettings).await
}

#[tauri::command]
async fn configure_device_history(state: tauri::State<'_,Worker>, days:u8, clear:bool) -> Answer<DeviceSettings> {
    ask(&state,|r|Task::ConfigureDevices(days,clear,r)).await
}

#[tauri::command]
async fn list_device_history(state: tauri::State<'_,Worker>, query:String, page:u32) -> Answer<DevicePage> {
    ask(&state,|r|Task::ListDevices(query,page,r)).await
}

#[tauri::command]
async fn read_device_timeline(state: tauri::State<'_,Worker>, adapter:String, mac:String) -> Answer<Vec<DeviceBucket>> {
    ask(&state,|r|Task::DeviceTimeline(adapter,mac,r)).await
}

#[tauri::command]
async fn export_device_history(app:tauri::AppHandle,state:tauri::State<'_,Worker>) -> Answer<String> {
    let csv=ask(&state,Task::DeviceHistoryCsv).await?;
    if csv.is_empty() {return Err("No device observations to export".into());}
    download(app,format!("AEGIS-device-history-{}.csv",epoch()),csv).await
}

static ANALYST_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
struct AnalystGuard;
impl Drop for AnalystGuard {
    fn drop(&mut self) { ANALYST_BUSY.store(false, std::sync::atomic::Ordering::Release); }
}
fn analyst_guard() -> Answer<AnalystGuard> {
    use std::sync::atomic::Ordering;
    ANALYST_BUSY.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
        .map(|_| AnalystGuard).map_err(|_| "ollama-busy".into())
}
#[tauri::command]
async fn analyst_models() -> Answer<Vec<String>> {
    let _guard = analyst_guard()?;
    aegis::analyst::models().await
}
#[tauri::command]
async fn analyst_explain(model: String, evidence: aegis::analyst::Evidence, topic: String, english: bool) -> Answer<String> {
    let _guard = analyst_guard()?;
    aegis::analyst::explain(model, evidence, topic, english).await
}

fn main() {
    tauri::Builder::default()
        .manage(LastAudit::default())
        .setup(|app|{
            app.manage(worker(app.path().app_local_data_dir().map_err(|e|e.to_string()))?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![smoke_ticks,clear_checks,export_audit,export_settings,export_inventory,read_host_names,resolve_device_name,device_history_settings,configure_device_history,list_device_history,read_device_timeline,export_device_history,analyst_models,analyst_explain,locate,inspect_ip,poll,history,read_event_archive,export_event_archive,set_event_archive,record_event_archive,report,export_report,compare_reports,export_comparison,context_usage,set_context,read_context,configure,export,read_checks,read_dns,set_tray,notify_local,start_eco,rendered])
        .run(tauri::generate_context!())
        .expect("AEGIS desktop initialization failed");
}
