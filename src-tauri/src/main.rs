#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use aegis::{core::{self, Answer, ControlStatus, Profile, Request}, epoch, history::Point};
use aegis::reports::{Slot,Bucket,Comparison};
use aegis::event_archive::Archive;
use aegis::activity::{Context as Minute,Usage};
use aegis::device_history::{Bucket as DeviceBucket, Page as DevicePage, Settings as DeviceSettings};
use aegis::core::Desktop as Worker;
use aegis::window_close::WindowClose;
use std::{io::Write, path::PathBuf, sync::mpsc, time::Duration};
use tauri::Manager;

#[tauri::command]
async fn poll(state:tauri::State<'_,Worker>,reset:bool,eco:bool)->Answer<serde_json::Value>{
    state.request(Request::Read(reset,eco)).await
}
#[tauri::command]
async fn history(state:tauri::State<'_,Worker>,from:i64,until:i64)->Answer<Vec<Point>>{
    if from<0 || until<=from || until-from>90_000_000{return Err("Invalid date range".into());}
    state.request(Request::History(from,until)).await
}
#[tauri::command]
async fn read_event_archive(state:tauri::State<'_,Worker>,from:i64,until:i64)->Answer<Archive>{
    if from<0 || until<=from || until-from>90_000_000{return Err("Invalid date range".into());}
    state.request(Request::Archive(from,until)).await
}
#[tauri::command]
async fn export_event_archive(app:tauri::AppHandle,state:tauri::State<'_,Worker>,from:i64,until:i64)->Answer<String>{
    let data=read_event_archive(state,from,until).await?;
    if data.entries.is_empty(){return Err("No archived events in this range".into());}
    download(app,format!("AEGIS-events-{}.csv",epoch()),aegis::event_archive::csv(&data)).await
}
#[tauri::command]
async fn set_event_archive(state:tauri::State<'_,Worker>,enabled:bool)->Answer<()>{
    state.request(Request::SetArchive(enabled)).await
}
#[tauri::command]
async fn record_event_archive(state:tauri::State<'_,Worker>,at:i64,counts:[u32;8])->Answer<()>{
    state.request(Request::RecordArchive(at,counts)).await
}
#[tauri::command]
async fn context_usage(state:tauri::State<'_,Worker>)->Answer<Usage>{
    state.request(Request::Usage).await
}
#[tauri::command]
async fn set_context(state:tauri::State<'_,Worker>,enabled:bool)->Answer<Usage>{
    state.request(Request::Details(enabled)).await
}
#[tauri::command]
async fn read_context(state:tauri::State<'_,Worker>,at:i64)->Answer<Option<Minute>>{
    if at<0{return Err("Invalid time".into())}
    state.request(Request::Minute(at)).await
}
#[tauri::command]
async fn report(state:tauri::State<'_,Worker>,slots:Vec<Slot>)->Answer<Vec<Bucket>> {
    if !Slot::valid(&slots) {return Err("Invalid time window".into());}
    state.request(Request::Report(slots)).await
}

#[tauri::command]
async fn compare_reports(state:tauri::State<'_,Worker>,current:Vec<Slot>,previous:Vec<Slot>)->Answer<Comparison>{
    if !Slot::valid_pair(&current,&previous){return Err("Invalid comparison windows".into());}
    state.request(Request::CompareReports(current,previous)).await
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
    state.request(Request::Configure(days)).await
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

fn hide_desktop(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    #[cfg(windows)]
    return window.hide();
    // Keep the window in the task switcher on desktops without a tray host.
    #[cfg(not(windows))]
    return window.minimize();
}

fn restore_desktop(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    window.show()?;
    window.unminimize()?;
    let _ = window.set_focus();
    Ok(())
}

fn build_tray(app: &tauri::AppHandle, enabled: bool, english: bool, close_to_tray: bool) -> tauri::Result<()> {
    use tauri::{menu::{Menu,MenuItem},tray::TrayIconBuilder};
    const ID:&str = "aegis-status";
    let close = app.state::<WindowClose>();
    close.set(false);
    let existing = app.tray_by_id(ID);
    if !enabled {
        if let Some(icon) = existing {
            #[cfg(windows)]
            if let Some(window) = app.get_webview_window("main") {
                if !window.is_visible()? { restore_desktop(&window)?; }
            }
            icon.set_visible(false)?;
        }
        return Ok(());
    }
    let show = MenuItem::with_id(app, "aegis-show", if english {"Open AEGIS"} else {"Pokaż AEGIS"}, true, None::<&str>)?;
    let label = match (cfg!(windows), english) {
        (true,true) => "Hide to tray", (true,false) => "Ukryj w zasobniku",
        (_,true) => "Minimize", (_,false) => "Minimalizuj",
    };
    let hide = MenuItem::with_id(app, "aegis-hide", label, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "aegis-quit", if english {"Quit desktop"} else {"Zakończ interfejs"}, true, None::<&str>)?;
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
                "aegis-show" => { let _ = restore_desktop(&window); },
                "aegis-hide" => { let _ = hide_desktop(&window); },
                "aegis-quit" => app.exit(0),
                _ => {}
            }
        }).build(app)?;
    }
    close.set(close_to_tray);
    Ok(())
}

#[tauri::command]
fn set_tray(app: tauri::AppHandle, enabled: bool, english: bool, close_to_tray: Option<bool>) -> Answer<()> {
    build_tray(&app,enabled,english,close_to_tray.unwrap_or(false)).map_err(|e|e.to_string())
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
        let test = build_tray(&app,true,false,false)
            .and_then(|_|build_tray(&app,true,true,true))
            .and_then(|_|build_tray(&app,false,true,false));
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
    if !state.request::<bool>(Request::RecentNeighbor(adapter,address)).await? {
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
    state.request(Request::DeviceSettings).await
}

#[tauri::command]
async fn configure_device_history(state: tauri::State<'_,Worker>, days:u8, clear:bool) -> Answer<DeviceSettings> {
    state.request(Request::ConfigureDevices(days,clear)).await
}

#[tauri::command]
async fn list_device_history(state: tauri::State<'_,Worker>, query:String, page:u32) -> Answer<DevicePage> {
    state.request(Request::ListDevices(query,page)).await
}

#[tauri::command]
async fn read_device_timeline(state: tauri::State<'_,Worker>, adapter:String, mac:String) -> Answer<Vec<DeviceBucket>> {
    state.request(Request::DeviceTimeline(adapter,mac)).await
}

#[tauri::command]
async fn export_device_history(app:tauri::AppHandle,state:tauri::State<'_,Worker>) -> Answer<String> {
    let csv:Vec<u8>=state.request(Request::DeviceHistoryCsv).await?;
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

#[tauri::command]
async fn core_status(state:tauri::State<'_,Worker>)->Answer<ControlStatus>{
    state.status().await
}

#[tauri::command]
async fn start_core(state:tauri::State<'_,Worker>,profile:Profile)->Answer<ControlStatus>{
    state.start(profile).await
}

#[tauri::command]
async fn enable_core_login(state:tauri::State<'_,Worker>,profile:Profile)->Answer<ControlStatus>{
    state.enable_login(profile).await
}

#[tauri::command]
async fn resume_core_login(state:tauri::State<'_,Worker>)->Answer<ControlStatus>{
    state.resume_login().await
}

#[tauri::command]
async fn stop_core(state:tauri::State<'_,Worker>)->Answer<ControlStatus>{
    state.stop().await
}

fn core_directory(arguments: &mut impl Iterator<Item=std::ffi::OsString>) -> Answer<PathBuf> {
    arguments.next().map(PathBuf::from).filter(|path| path.is_absolute())
        .ok_or_else(|| "Core requires an absolute app-data directory".into())
}

fn core_profile(arguments: &mut impl Iterator<Item=std::ffi::OsString>) -> Answer<(PathBuf, Profile)> {
    let dir = core_directory(arguments)?;
    let interval = arguments.next().and_then(|value| value.to_str()?.parse().ok())
        .ok_or("Invalid background sampling interval")?;
    let mode = arguments.next().ok_or("Missing background sampling mode")?;
    let eco = if mode == "eco" { true } else if mode == "standard" { false }
        else { return Err("Invalid background sampling mode".into()); };
    if arguments.next().is_some() { return Err("Unexpected background arguments".into()); }
    Ok((dir, Profile { interval, eco }))
}

fn run_core_command(command: &str, arguments: &mut impl Iterator<Item=std::ffi::OsString>) -> Answer<()> {
    match command {
        #[cfg(windows)]
        "--aegis-supervise-core" => {
            let path = core_directory(arguments)?;
            if arguments.next().is_some() { return Err("Unexpected background arguments".into()); }
            core::autostart::supervise(&path)
        }
        "--aegis-core" => {
            let (path, profile) = core_profile(arguments)?;
            core::run(&path, profile)
        }
        "--aegis-managed-core" | "--aegis-login-off" => {
            let path = core_directory(arguments)?;
            if arguments.next().is_some() { return Err("Unexpected background arguments".into()); }
            if command == "--aegis-managed-core" {
                core::autostart::run(&path)
            } else if path.is_dir() {
                let worker = Worker::spawn(Ok(path)).map_err(|error| error.to_string())?;
                core::runtime().map_err(|error| error.to_string())?.block_on(worker.stop())?;
                Ok(())
            } else {
                Ok(())
            }
        }
        "--aegis-login-on" => {
            let (path, profile) = core_profile(arguments)?;
            let worker = Worker::spawn(Ok(path)).map_err(|error| error.to_string())?;
            core::runtime().map_err(|error| error.to_string())?.block_on(worker.enable_login(profile))?;
            Ok(())
        }
        _ => Err("Unknown Core command".into()),
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let command = args.next();
    if let Some(command @ ("--aegis-core" | "--aegis-managed-core" | "--aegis-supervise-core" | "--aegis-login-on" | "--aegis-login-off")) = command.as_deref().and_then(std::ffi::OsStr::to_str) {
        if let Err(error) = run_core_command(command, &mut args) {
            eprintln!("AEGIS Core: {error}");
            std::process::exit(1);
        }
        return;
    }

    tauri::Builder::default()
        .manage(LastAudit::default())
        .manage(WindowClose::default())
        .on_window_event(|window, event| {
            if window.label() != "main" { return; }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();
                if app.state::<WindowClose>().intercept(|| {
                    app.get_webview_window("main").is_some_and(|window| hide_desktop(&window).is_ok())
                }) {
                    api.prevent_close();
                }
            }
        })
        .setup(|app|{
            app.manage(Worker::spawn(app.path().app_local_data_dir().map_err(|e|e.to_string()))?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![core_status,start_core,enable_core_login,resume_core_login,stop_core,smoke_ticks,clear_checks,export_audit,export_settings,export_inventory,read_host_names,resolve_device_name,device_history_settings,configure_device_history,list_device_history,read_device_timeline,export_device_history,analyst_models,analyst_explain,locate,inspect_ip,poll,history,read_event_archive,export_event_archive,set_event_archive,record_event_archive,report,export_report,compare_reports,export_comparison,context_usage,set_context,read_context,configure,export,read_checks,read_dns,set_tray,notify_local,start_eco,rendered])
        .run(tauri::generate_context!())
        .expect("AEGIS desktop initialization failed");
}
