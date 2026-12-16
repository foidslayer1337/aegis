import { Help } from './Help'
import { version } from '../package.json'
import { SettingsBackup } from './SettingsBackup'
import { HistoryPrivacy } from './ActivityLog'
import './activity.css'
import { useState, useEffect, useRef, lazy, Suspense } from 'react'
import { createRoot } from 'react-dom/client'
import { invoke } from '@tauri-apps/api/core'
import { BrainCircuit, Earth, Activity, FileChartColumn, ArrowRight, Bell, Radar, ShieldCheck, Stethoscope, ChevronRight, CircleAlert, Command, Download, History, LayoutGrid, LoaderCircle, LockKeyhole, Monitor, Network, Pause, Play, RotateCw, Search, Settings2, Waypoints, X } from 'lucide-react'
import mark from '../assets/mark.svg'
import { useMonitor } from './useMonitor'
import { validSettings, selectRate, type Point } from './model'
import { Chart, clock, type L } from './charts'
import { Adapters, Apps, Connections, HistoryView, Metrics, Preferences, SystemPanel, type Go, type Page } from './views'
import { Devices } from './Devices'
import { Diagnostics, Events, LanSummary } from './Insights'
import { displayName, findDevices, profileKey, restoreLabels, updateProfile, type Profile } from './lan'
import './theme.css'
import './lan.css'
import { DnsCard, Protection, useReading } from './Protection'
import { cadence, type Audit, type Dns } from './review'
import './protection.css'
import { Notices, Pulse, useNotices } from './Notices'
import './alerts.css'
import { Reports } from './Reports'
import './reports.css'
import './console.css'

const LiveMap=lazy(()=>import('./Atlas').then(m=>({default:m.LiveMap})))

const Analyst=lazy(()=>import('./Analyst').then(m=>({default:m.Analyst})))

const pages=[
  ['dashboard',LayoutGrid,'Przegląd','Overview'],
  ['system',Monitor,'System','System'],
  ['network',Activity,'Ruch sieciowy','Live traffic'],
  ['connections',Waypoints,'Połączenia','Connections'],
  ['map',Earth,'Mapa połączeń','Connection map'],
  ['devices',Radar,'Urządzenia','Devices'],
  ['diagnostics',Stethoscope,'Diagnostyka','Diagnostics'],
  ['protection',ShieldCheck,'Ochrona','Protection'],
  ['events',Bell,'Zdarzenia','Events'],
  ['history',History,'Historia','History'],
  ['reports',FileChartColumn,'Raporty','Reports'],
  ['analyst',BrainCircuit,'Analityk','Analyst'],
  ['settings',Settings2,'Ustawienia','Settings']
] as const
function load(){
  try{return validSettings(JSON.parse(localStorage.getItem('prefs')??'{}'))}
  catch{return validSettings({})}
}
function App({startEco,smokeTicks}:{startEco:boolean;smokeTicks:number|null}){
  const [override,forceEco]=useState(startEco)
  const [cfg,setCfg]=useState(load)
  const [profiles,setProfiles]=useState<Profile[]|null>(()=>{
    try{return restoreLabels(localStorage.getItem(profileKey))}catch{return null}
  })
  const [focus,setFocus]=useState('')
  const [seen,setSeen]=useState(0)
  const [page,setPage]=useState<Page>('dashboard')
  const [query,setQuery]=useState('')
  const [paused,setPaused]=useState(false)
  const [palette,setPalette]=useState(false)
  const [search,setSearch]=useState('')
  const [adapter,setAdapter]=useState('')
  const [range,setRange]=useState(60)
  const [notice,notify]=useState('')
  const [detail,setDetail]=useState(false)
  const [exporting,setExporting]=useState(false)
  const scroller=useRef<HTMLElement>(null)
  const dialog=useRef<HTMLDialogElement>(null)
  const trayRequested=useRef(false)
  const searchInput=useRef<HTMLInputElement>(null)
  const audit=useReading<Audit>('read_checks')
  const dns=useReading<Dns>('read_dns')
  const t:L=(a,b)=>cfg.en?b:a
  const eco=override||cfg.eco
  const alerts=useNotices(t,cfg.en,profiles??[],notify)
  const interval=cadence(cfg.interval,eco,false)
  const {snapshot:s,series,session,error,days,retryNow,configure}=useMonitor(interval,paused,eco,alerts.rules,alerts.onChanges)
  useEffect(()=>{
    if(page==='settings'&&query==='notices')document.querySelector('.notices')?.scrollIntoView({block:'start'})
  },[page,query])
  const active=pages.find(([id])=>id===page)!
  const go:Go=(id,q='')=>{
    setPage(id);setQuery(q);setFocus('');setPalette(false);setSearch('');setAdapter('')
    scroller.current?.scrollTo(0,0)
  }
  const selectDevice=(id:string)=>{go('devices');setFocus(id)}
  const lastChange=session.log[0]?.at??0
  useEffect(()=>{if(page==='events')setSeen(lastChange)},[lastChange,page])
  const unread=page==='events'?0:session.log.filter(e=>e.at>seen).length
  const storeLabels=(next:Profile[])=>{
    try{
      if(next.length)localStorage.setItem(profileKey,JSON.stringify(next))
      else localStorage.removeItem(profileKey)
      setProfiles(next)
      notify(t('Zaktualizowano oznaczenia urządzeń','Device labels updated'))
      return true
    }catch{notify(t('Błąd zapisu lokalnego','Local storage failed'));return false}
  }
  const saveLabel=(id:string,name:string,trusted:boolean)=>{
    if(!profiles)return false
    try{return storeLabels(updateProfile(profiles,id,name,trusted))}
    catch{notify(t('Limit 256 zapisanych oznaczeń','Limit of 256 saved labels'));return false}
  }
  useEffect(()=>{
    document.documentElement.lang=cfg.en?'en':'pl'
    try{localStorage.setItem('prefs',JSON.stringify(cfg))}catch(e){notify(String(e))}
  },[cfg])
  useEffect(()=>{
    const key=(e:KeyboardEvent)=>{
      if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='k'){
        e.preventDefault();setSearch('');setPalette(x=>!x)
      }
      if(e.code==='Space'&&e.target===document.body&&s&&!palette){
        e.preventDefault();setPaused(x=>!x)
      }
    }
    window.addEventListener('keydown',key)
    return ()=>window.removeEventListener('keydown',key)
  },[!!s,palette])
  useEffect(()=>{
    if(palette){
      dialog.current?.showModal()
      searchInput.current?.focus()
    }
    else dialog.current?.close()
  },[palette])
  useEffect(()=>{
    if(!notice)return
    const handle=setTimeout(()=>notify(''),8000)
    return ()=>clearTimeout(handle)
  },[notice])
  useEffect(()=>{
    if(smokeTicks!==null && series.length===smokeTicks && s?.point.cpu!=null && s.memory>0 && s.processes.length && s.adapters.length && document.querySelector('.metric')){
      void invoke('rendered').catch(e=>notify(String(e)))
    }
  },[series.length])
  useEffect(()=>{
    let cancelled=false
    if(!cfg.tray&&!trayRequested.current)return
    trayRequested.current=cfg.tray
    void invoke('set_tray',{enabled:cfg.tray,english:cfg.en}).catch(()=>{
      if(cancelled)return
      notify(t('Zasobnik systemowy jest niedostępny','System tray unavailable'))
      if(cfg.tray)setCfg(old=>({...old,tray:false}))
    })
    return ()=>{cancelled=true}
  },[cfg.tray,cfg.en])
  const save=async(points:Point[])=>{
    if(exporting)return
    setExporting(true)
    try{
      const path=await invoke<string>('export',{points})
      notify(t('Zapisano plik ','Saved file ')+path)
    }catch(e){notify(String(e))}finally{setExporting(false)}
  }
  const choose=(name:string)=>{go('network');setAdapter(name)}
  const data=page==='dashboard'||page==='system'?series.map(x=>x.p):[]
  const selected=page==='network'?series.map(x=>selectRate(x,adapter)):[]
  const term=search.trim().toLowerCase()
  const matchingPages=pages.filter(([, ,a,b])=>(a+' '+b).toLowerCase().includes(term))
  const matchingDevices=term?findDevices(session.devices,profiles??[],term).slice(0,5):[]
  const matchingProcesses=term?s?.processes.filter(p=>(p.name+' '+p.pid).toLowerCase().includes(term)).slice(0,5)??[]:[]
  const status=error?t('Błąd odczytu','Read error'):paused?t('Pauza','Paused'):s?t('Na żywo','Live'):t('Łączenie','Starting')
  return <div id="shell" className={cfg.color+(eco?' eco':'')+(cfg.quiet||eco?' quiet':'')}>
    <aside><div className="brand"><img src={mark} alt=""/><span>AEGIS</span></div>
      <nav>{pages.map(([id,Icon,pl,en],i)=><div key={id}>
        {(i===0||i===2||i===7)&&<small>{[t('Monitor','Monitor'),t('Sieć','Network'),t('Narzędzia','Tools')][i===7?2:i/2]}</small>}
        <button data-nav={id} title={t(pl,en)} aria-label={t(pl,en)} aria-current={page===id?'page':undefined} onClick={()=>go(id)}><Icon/><span>{t(pl,en)}</span></button>
      </div>)}</nav>
      <div className="local"><LockKeyhole/><div><b>{t('Tryb lokalny','Local mode')}</b><p>AEGIS · {version}</p></div></div>
    </aside>
    <main ref={scroller}>
      <header><div className="crumb"><Monitor/><span>{t('Ten komputer','This computer')}</span><ChevronRight/>{t(active[2],active[3])}</div>
        <button className="search" onClick={()=>{setSearch('');setPalette(true)}}><Search/>{t('Szukaj','Search')}<kbd>Ctrl K</kbd></button>
        <button className="icon bell" onClick={()=>go('events')} title={t('Zdarzenia','Events')} aria-label={t('Nieprzeczytane zdarzenia','Unread events')+' '+unread}><Bell/>{unread>0&&<b>{unread>99?'99+':unread}</b>}</button>
        <button className="icon" data-action="pause" disabled={!s} onClick={()=>setPaused(v=>!v)} aria-label={paused?t('Wznów','Resume'):t('Wstrzymaj','Pause')} title={paused?t('Wznów','Resume'):t('Wstrzymaj','Pause')}>{paused?<Play/>:<Pause/>}</button>
      </header>
      <article key={page}>
        <div className="intro"><div><h1>{t(active[2],active[3])}</h1>
          <div className="subtitle"><span className={'indicator '+(error||paused?'inactive':'')}><i/>{status}</span>
          {s&&<><time>{clock(s.point.at)}</time><span>·</span><span>{interval} s{eco?' · ECO':''}</span></>}</div></div>
          {s&&page==='network'&&<div className="controls"><select aria-label={t('Interfejs','Interface')} value={adapter} onChange={e=>setAdapter(e.target.value)}>
            <option value="">{t('Wszystkie interfejsy','All interfaces')}</option>
            {adapter&&!s.adapters.some(a=>a.name===adapter)&&<option value={adapter}>{adapter} · {t('odłączony','disconnected')}</option>}
            {s.adapters.map(a=><option key={a.name}>{a.name}</option>)}</select>
            <button className="action" disabled={exporting||!selected.length} onClick={()=>save(selected.filter(p=>p.at>=s.point.at-range*1000))}><Download/>CSV</button></div>}
          {page==='dashboard'&&s&&<span className="os">{s.os}</span>}
          {s&&(page==='system'||page==='connections'||page==='map')&&
            <span className="os">{t('Odczyt procesów i TCP','Process and TCP snapshot')} · {clock(s.inventory_at)}</span>}
        </div>
        {error&&<div className="warning" role="alert"><CircleAlert/><div>{t('Odczyt przerwany. ','Sampling interrupted. ')}{error}</div><button onClick={()=>{setPaused(false);retryNow()}}><RotateCw/>{t('Ponów','Retry')}</button></div>}
        {s?.errors.length?<div className="warning"><CircleAlert/><div><button onClick={()=>setDetail(v=>!v)}>{t('Część danych jest niedostępna','Some data is unavailable')} ({s.errors.length}) · {detail?t('Ukryj','Hide'):t('Szczegóły','Details')}</button>{detail&&s.errors.map((e,i)=><p key={i}>{e}</p>)}</div></div>:null}
        {!s&&!error&&<div className="empty"><LoaderCircle className="spin"/> {t('Odczyt liczników systemowych…','Reading system counters…')}</div>}
        {s&&series.length>0&&<>
          {(page==='dashboard'||page==='system')&&<Metrics s={s} data={data} t={t} eco={eco}/>}
          {page==='dashboard'&&<>
            <div className="split dashboard"><Chart points={data} range={range} setRange={setRange} t={t}/><Apps s={s} t={t} go={go}/></div>
            <LanSummary s={s} session={session} t={t} go={go}/>
            <Pulse audit={audit.data} log={session.log} t={t} go={go}/>
            <Adapters s={s} t={t} compact choose={choose}/>
          </>}
          {page==='system'&&<SystemPanel s={s} t={t} go={go} query={query} setQuery={setQuery}/>}
          {page==='network'&&<>
            <Chart points={selected} range={range} setRange={setRange} t={t}/>
            <p className="hint"><Network/>{t('RX i TX to liczniki systemowe. Suma kart może dwukrotnie uwzględniać ruch przez VPN. CSV obejmuje widoczny zakres.','RX and TX are system counters. Adapter totals can double-count VPN traffic. CSV includes the visible range.')}</p>
            <Adapters s={s} t={t} choose={choose}/>
          </>}
          {page==='connections'&&<Connections s={s} t={t} query={query} setQuery={setQuery}/>}
          {page==='map'&&<Suspense fallback={<section className="card"><LoaderCircle/></section>}><LiveMap s={s} t={t} go={go}/></Suspense>}
          {page==='devices'&&<>
            {!profiles&&<div className="warning" role="alert">{t('Nie udało się odczytać oznaczeń. Zapis zablokowany.','Unreadable labels. Saving disabled.')}
              <button onClick={()=>{if(window.confirm(t('Usunąć nieczytelne oznaczenia?','Delete unreadable labels?')))storeLabels([])}}>{t('Wyczyść','Clear')}</button></div>}
            <Devices key={focus} session={session} lan={s.lan} t={t} profiles={profiles??[]} initial={query} focus={focus}
              save={saveLabel} clear={()=>storeLabels([])} connections={ip=>go('connections','ip:'+ip)}/>
          </>}
          {page==='diagnostics'&&<><Diagnostics s={s} t={t} go={go}/><DnsCard reading={dns} t={t}/></>}
          {page==='events'&&<Events session={session} t={t} go={go} profiles={profiles??[]} select={selectDevice}/>}
          {page==='history'&&<HistoryView key={query} initial={query} t={t} days={days} go={go} save={save} at={s.point.at}/>}
          {page==='reports'&&<Reports t={t} days={days} go={go} notify={notify} at={s.point.at}/>}

        </>}
        {page==='protection'&&<Protection reading={audit} t={t} go={go} notify={notify}/>}
        {page==='analyst'&&<Suspense fallback={<section className="card"><LoaderCircle/></section>}><Analyst audit={audit.data} s={s} t={t}/></Suspense>}
        {page==='settings'&&<>
          <Preferences t={t} days={days} configure={configure} cfg={{...cfg,eco}}
            setCfg={next=>{if(override&&next.eco){setCfg({...next,eco:cfg.eco})}else{forceEco(false);setCfg(next)}}} notify={notify}/>
          {!!days&&<HistoryPrivacy t={t} at={s?.point.at??Date.now()}/>}
          <Notices controls={alerts} t={t} at={Date.now()}/>
          <Help t={t} go={go}/>
          <SettingsBackup cfg={cfg} rules={alerts.rules} t={t} notify={notify}
            apply={backup=>{
              const old=localStorage.getItem('prefs')
              localStorage.setItem('prefs',JSON.stringify(backup.settings))
              try{alerts.restore(backup.alerts)}catch(e){
                if(old===null)localStorage.removeItem('prefs')
                else localStorage.setItem('prefs',old)
                throw e
              }
              forceEco(false)
              setCfg(backup.settings)
              notify(t('Przywrócono ustawienia','Settings restored'))
            }}/>
        </>}
      </article>
    </main>
    <dialog ref={dialog} onCancel={()=>setPalette(false)} onClick={e=>{if(e.target===dialog.current)setPalette(false)}}>
      <div className="palette">
        <form onSubmit={e=>{
          e.preventDefault()
          const value=searchInput.current?.value.trim().toLowerCase()??''
          const match=pages.find(([, ,a,b])=>(a+' '+b).toLowerCase().includes(value))
          if(value==='dns')go('diagnostics')
          else if(match)go(match[0])
          else if(value&&matchingDevices.length===1)selectDevice(matchingDevices[0].id)
          else if(value)go('connections',value)
        }}>
          <Command/>
          <input ref={searchInput} type="search" autoComplete="off" value={search}
            onChange={e=>setSearch(e.target.value)}
            aria-label={t('Szukaj','Search')}
            placeholder={t('Widok, proces, IP lub port…','View, process, IP or port…')}/>
          <button type="submit" className="icon" aria-label="Enter"><ArrowRight/></button>
          <button type="button" className="icon" aria-label="Esc" onClick={()=>setPalette(false)}><X/></button>
        </form>
        {term==='dns'&&<button onClick={()=>go('diagnostics')}><Stethoscope/>{t('Diagnostyka DNS','DNS diagnostics')}<ArrowRight/></button>}
        {matchingPages.map(([id,I,a,b])=><button key={id} onClick={()=>go(id)}><I/>{t(a,b)}<ArrowRight/></button>)}
        {matchingDevices.map(d=><button key={d.id} onClick={()=>selectDevice(d.id)}><Radar/>{displayName(d,profiles??[])} · {d.mac}<ArrowRight/></button>)}
        {term&&<button onClick={()=>go('connections',term)}><Waypoints/>{t('Filtruj połączenia','Filter connections')} · {term}<ArrowRight/></button>}
        {matchingProcesses.map(p=><button key={p.pid} onClick={()=>go('system',String(p.pid))}><Monitor/>{p.name} · {p.pid}<ArrowRight/></button>)}
      </div>
    </dialog>
    {notice&&<div className="toast" role="status">{notice}<button className="icon" onClick={()=>notify('')}><X/></button></div>}
  </div>
}
const root=createRoot(document.getElementById('root')!)
void invoke<boolean>('start_eco').catch(()=>false).then(async startEco=>{
  const smokeTicks=await invoke<number|null>('smoke_ticks',{eco:startEco}).catch(()=>null)
  root.render(<App startEco={startEco} smokeTicks={smokeTicks}/>)
})
