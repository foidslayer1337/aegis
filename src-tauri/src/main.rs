#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use aegis::{epoch, history::{History,Point}, Collector, Snapshot};
use rusqlite::Connection;
use serde::Serialize;
use std::{io::Write, path::PathBuf, sync::mpsc::{self,SyncSender}, time::Duration};
use tauri::Manager;

type Answer<T> = Result<T, String>;
type Reply<T> = SyncSender<Answer<T>>;
#[derive(Serialize)]
struct Frame {
    sample:Snapshot,
    retention:Option<u8>,
}
enum Task {
    Read(bool,Reply<Frame>),
    History(i64,i64,Reply<Vec<Point>>),
    Configure(u8,Reply<()>),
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
                Task::Read(reset,reply)=>{
                    let result=source.as_mut().map_err(|e|e.clone()).map(|source|{
                        let mut sample=source.sample(reset);
                        let retention=match &mut store {
                            Ok(db)=>match db.retention(){
                                Ok(days)=>{
                                    if !reset && days>0 {
                                        if let Err(e)=db.save(&sample.point,days){
                                            sample.errors.push(format!("SQLite: {e}"));
                                        }
                                    }
                                    Some(days)
                                }
                                Err(e)=>{sample.errors.push(format!("SQLite: {e}"));None}
                            },
                            Err(e)=>{sample.errors.push(format!("SQLite: {e}"));None}
                        };
                        Frame{sample,retention}
                    });
                    let _=reply.send(result);
                }
                Task::History(from,until,reply)=>{
                    let _=reply.send(store.as_ref().map_err(Clone::clone)
                        .and_then(|db|db.list(from,until).map_err(|e|e.to_string())));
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
async fn poll(state:tauri::State<'_,Worker>,reset:bool)->Answer<Frame>{
    ask(&state,|r|Task::Read(reset,r)).await
}
#[tauri::command]
async fn history(state:tauri::State<'_,Worker>,from:i64,until:i64)->Answer<Vec<Point>>{
    if from<0 || until<=from || until-from>90_000_000{return Err("Invalid date range".into());}
    ask(&state,|r|Task::History(from,until,r)).await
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
#[tauri::command]
fn rendered(app:tauri::AppHandle){
    // CI launches the release binary with this flag. Only the rendered UI signals success.
    if std::env::var("AEGIS_SMOKE_TEST").as_deref()==Ok("1"){ app.exit(0); }
}

fn main() {
    tauri::Builder::default()
        .setup(|app|{
            app.manage(worker(app.path().app_local_data_dir().map_err(|e|e.to_string()))?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![poll,history,configure,export,rendered])
        .run(tauri::generate_context!())
        .expect("AEGIS desktop initialization failed");
}
