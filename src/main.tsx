import { EventArchive } from './EventArchive'
import { CoreControls } from './CoreControls'
import { AppTraffic } from './AppTraffic'
import { CommandMenu, type MenuItem } from './CommandMenu'
import { appCommand, matchCommands } from './commands'
import { Help } from './Help'
import { version } from '../package.json'
import { SettingsBackup } from './SettingsBackup'
import { HistoryPrivacy } from './ActivityLog'
import './activity.css'
import { useState, useEffect, useRef, useCallback, lazy, Suspense } from 'react'
import { createRoot } from 'react-dom/client'
import { invoke } from '@tauri-apps/api/core'
import { BrainCircuit, Earth, Activity, FileChartColumn, Bell, Radar, ShieldCheck, Stethoscope, ChevronRight, CircleAlert, Columns3, Download, History, Layers, LayoutGrid, LoaderCircle, LockKeyhole, Monitor, Network, Pause, Play, RotateCw, ScanSearch, Settings2, Waypoints, X, Terminal } from 'lucide-react'
import mark from '../assets/mark.svg'
import { useMonitor } from './useMonitor'
import { validSettings, selectRate, type CoreStatus, type Point, speed } from './model'
import { Chart, clock, type L } from './charts'
import { Adapters, Apps, Connections, HistoryView, Metrics, Preferences, SystemPanel, type Go, type Page } from './views'
import { Devices } from './Devices'
import { readMacRegistry, registryBytes, type MacRegistry } from './macPrefixes'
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
import { IpIntelligence } from './IpIntelligence'
import './reports.css'
import './console.css'

const LiveMap=lazy(()=>import('./Atlas').then(m=>({default:m.LiveMap})))

const Analyst=lazy(()=>import('./Analyst').then(m=>({default:m.Analyst})))

const pages=[
  ['dashboard',LayoutGrid,'Przegląd','Overview'],
  ['system',Monitor,'System','System'],
  ['network',Activity,'Ruch sieciowy','Live traffic'],
  ['app-traffic',Layers,'Ruch aplikacji','Application traffic'],
  ['connections',Waypoints,'Połączenia','Connections'],
  ['map',Earth,'Mapa połączeń','Connection map'],
  ['ip',ScanSearch,'Sprawdź IP','IP Intelligence'],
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
  const [macRegistry,setMacRegistry]=useState<MacRegistry>(()=>new Map())
  const [importingRegistry,setImportingRegistry]=useState(false)
  const [focus,setFocus]=useState('')
  const [seen,setSeen]=useState(0)
  const [page,setPage]=useState<Page>('dashboard')
  const [query,setQuery]=useState('')
  const [paused,setPaused]=useState(false)
  const [palette,setPalette]=useState(false)
  const [compact,setCompact]=useState(()=>{
    try { return localStorage.getItem('aegis.compact') === '1' } catch { return false }
  })
  const [search,setSearch]=useState('')
  const [adapter,setAdapter]=useState('')
  const [range,setRange]=useState(60)
  const [notice,notify]=useState('')
  const [detail,setDetail]=useState(false)
  const [exporting,setExporting]=useState(false)
  const scroller=useRef<HTMLElement>(null)
  const trayRequested=useRef(false)
  const pageTitle=useRef<HTMLHeadingElement>(null)
  const audit=useReading<Audit>('read_checks')
  const dns=useReading<Dns>('read_dns')
  const t:L=(a,b)=>cfg.en?b:a
  const eco=override||cfg.eco
  const alerts=useNotices(t,cfg.en,profiles??[],notify)
  const interval=cadence(cfg.interval,eco,false)
  const {snapshot:s,series,session,error,days,retryNow,configure,archiveError,archiveRevision,core,setCore}=useMonitor(interval,paused,eco,alerts.rules,alerts.onChanges)
  const updateCore=useCallback((status:CoreStatus,modeChanged=false)=>{
    setCore(status.background?status:null)
    if(modeChanged)retryNow()
  },[retryNow,setCore])
  const background=!!core?.background
  const pauseAction=background
    ?paused?t('Wznów podgląd','Resume display'):t('Wstrzymaj podgląd','Pause display')
    :paused?t('Wznów próbkowanie','Resume sampling'):t('Wstrzymaj próbkowanie','Pause sampling')
  useEffect(()=>{
    if(page==='settings'&&query==='notices')document.querySelector('.notices')?.scrollIntoView({block:'start'})
  },[page,query])
  const active=pages.find(([id])=>id===page)!
  const go:Go=(id,q='')=>{
    setPage(id);setQuery(q);setFocus('');setPalette(false);setSearch('');setAdapter('')
    scroller.current?.scrollTo(0,0)
  }
  const selectDevice=(id:string)=>{go('devices');setFocus(id)}
  const openPalette=()=>{setSearch('');setPalette(true)}
  const toggleCompact=()=>{
    const next=!compact
    setCompact(next)
    try { localStorage.setItem('aegis.compact',next?'1':'0') } catch { /* use the current session */ }
  }
  const goFromPalette=(run:()=>void)=>{
    setPalette(false)
    run()
    requestAnimationFrame(()=>pageTitle.current?.focus({preventScroll:true}))
  }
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
  const importRegistry=async(files:File[])=>{
    if(!files.length || importingRegistry)return
    if(files.length>3 || files.reduce((total,file)=>total+file.size,0)>registryBytes){
      notify(t('Wybierz do trzech plików CSV, łącznie do 16 MiB.','Choose up to three CSV files, totaling up to 16 MiB.'))
      return
    }
    setImportingRegistry(true)
    try {
      const decoder=new TextDecoder('utf-8',{fatal:true})
      const texts=await Promise.all(files.map(async file=>decoder.decode(await file.arrayBuffer())))
      const registry=readMacRegistry(texts)
      setMacRegistry(registry)
      notify(t('Wczytane prefiksy MAC','Loaded MAC prefixes')+' · '+registry.size)
    }catch{
      notify(t('Błędny plik rejestru MAC. Sprawdź format CSV IEEE i kodowanie UTF-8.',
        'Invalid MAC registry file. Check the IEEE CSV format and UTF-8 encoding.'))
    }finally{
      setImportingRegistry(false)
    }
  }
  useEffect(()=>{
    document.documentElement.lang=cfg.en?'en':'pl'
    try{localStorage.setItem('prefs',JSON.stringify(cfg))}catch(e){notify(String(e))}
  },[cfg])
  useEffect(()=>{
    const key=(e:KeyboardEvent)=>{
      if(e.defaultPrevented || e.isComposing || e.repeat) return
      const otherModal=document.querySelector('dialog[open]:not(.commandDialog)')
      if((e.ctrlKey||e.metaKey)&&!e.altKey&&e.key.toLowerCase()==='k'&&!otherModal){
        e.preventDefault()
        setSearch('')
        setPalette(x=>!x)
      }
      if(e.key==='/'&&!e.ctrlKey&&!e.metaKey&&!e.altKey&&!palette&&!otherModal){
        const target=e.target
        if(target instanceof HTMLElement&&target.closest('input,textarea,select,button,[contenteditable="true"]'))return
        const localFilter=scroller.current?.querySelector<HTMLInputElement>('.filter input[type="search"]')
        if(localFilter){
          e.preventDefault()
          localFilter.focus()
          localFilter.select()
        }
      }
      if(e.code==='Space'&&e.target===document.body&&s&&!palette&&!otherModal){
        e.preventDefault()
        setPaused(x=>!x)
      }
    }
    window.addEventListener('keydown',key)
    return ()=>window.removeEventListener('keydown',key)
  },[!!s,palette])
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
    void invoke('set_tray',{enabled:cfg.tray,english:cfg.en,closeToTray:cfg.closeToTray}).catch(()=>{
      if(cancelled)return
      notify(t('Zasobnik systemowy jest niedostępny','System tray unavailable'))
      if(cfg.tray)setCfg(old=>({...old,tray:false,closeToTray:false}))
    })
    return ()=>{cancelled=true}
  },[cfg.tray,cfg.en,cfg.closeToTray])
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
  const aliases:Record<Page,string>={
    dashboard:'overview dashboard',system:'processes procesy cpu ram pid',network:'rx tx bandwidth transfer',
    'app-traffic':'tcp pid procesy download upload przepustowosc transfer ranking',
    connections:'tcp udp sockets gniazda',map:'ip country geo mapa',ip:'adres operator asn lookup',devices:'lan radar topology topologia',
    diagnostics:'routes gateway brama',protection:'audit audyt firewall secure boot',
    events:'alerts alerty log journal',history:'time machine historia',reports:'pdf csv json eksport',
    analyst:'ollama ai lokalny model',settings:'settings preferencje ustawienia'
  }
  const commandItems:MenuItem[]=[]
  if(palette){
    const command=appCommand(search)
    if(command)commandItems.push({
      id:'app-command',icon:Terminal,context:command.argument,
      label:command.name==='ip'?t('Sprawdź IP','Inspect IP'):t('Filtruj połączenia','Filter connections'),
      run:()=>go(command.name==='ip'?'ip':'connections',command.argument)
    })
    const fixed:MenuItem[]=pages.map(([id,icon,pl,en])=>({
      id,icon,label:t(pl,en),hints:pl+' '+en+' '+aliases[id],context:t('Widok','View'),run:()=>go(id)
    }))
    fixed.push(
      {id:'dns',icon:Stethoscope,label:t('Diagnostyka DNS','DNS diagnostics'),hints:'dns resolvers resolver',
        context:t('Widok','View'),run:()=>go('diagnostics')},
      {id:'archive-events',icon:History,label:t('Archiwum zdarzeń','Event archive'),hints:'saved archive archiwum journal',context:t('Widok','View'),run:()=>go('events','archive')},
      {id:'density',icon:Columns3,label:compact?t('Zwiększ odstępy','Use comfortable spacing'):t('Zagęść widok','Use compact spacing'),
        hints:'compact comfortable density gęstość',context:t('Akcja','Action'),run:toggleCompact}
    )
    if(s)fixed.push({id:'sampling',icon:paused?Play:Pause,label:pauseAction,
      hints:'pause resume live sampling',context:t('Akcja','Action'),run:()=>setPaused(!paused)})
    if(!command)commandItems.push(...matchCommands(fixed,term))
    if(!command&&term){
      commandItems.push(...findDevices(session.devices,profiles??[],term).slice(0,5).map(d=>({
        id:'device:'+d.id,icon:Radar,label:displayName(d,profiles??[]),context:d.mac,run:()=>selectDevice(d.id)
      })))
      commandItems.push(...(s?.processes.filter(p=>(p.name+' '+p.pid).toLowerCase().includes(term)).slice(0,5)??[]).map(p=>({
        id:'process:'+p.pid,icon:Monitor,label:p.name||t('Proces','Process'),context:'PID '+p.pid,run:()=>go('system','pid:'+p.pid)
      })))
      commandItems.push({id:'socket-filter',icon:Waypoints,label:t('Filtruj połączenia','Filter connections'),
        context:search.trim(),run:()=>go('connections',term)})
    }
  }
  const status=error?t('Błąd odczytu','Read error'):
    paused?(background?t('Pauza podglądu','Display paused'):t('Pauza','Paused')):
      s?(background?t('W tle','Background'):t('Na żywo','Live')):t('Łączenie','Starting')
  return <div id="shell" className={cfg.color+(eco?' eco':'')+(cfg.quiet||eco?' quiet':'')+(compact?' compact':'')}>
    <aside><div className="brand"><img src={mark} alt=""/><span>AEGIS</span></div>
      <nav aria-label={t('Widoki AEGIS','AEGIS views')}>{pages.map(([id,Icon,pl,en])=><div key={id} data-nav-group={id==='network'||id==='protection'?'start':undefined}>
        {id==='dashboard'&&<small>Monitor</small>}
        {id==='network'&&<small>{t('Sieć','Network')}</small>}
        {id==='protection'&&<small>{t('Narzędzia','Tools')}</small>}
        <button data-nav={id} title={t(pl,en)} aria-label={t(pl,en)} aria-current={page===id?'page':undefined} onClick={()=>go(id)}><Icon/><span>{t(pl,en)}</span></button>
      </div>)}</nav>
      <div className="local"><LockKeyhole/><div><b>{t('Tryb lokalny','Local mode')}</b><p>AEGIS · {version}</p></div></div>
    </aside>
    <main ref={scroller}>
      <header><div className="crumb"><Monitor/><span>{t('Ten komputer','This computer')}</span><ChevronRight/>{t(active[2],active[3])}</div>
        <button className="search" onClick={openPalette} aria-haspopup="dialog"><Terminal aria-hidden="true"/>{t('Wpisz polecenie…','Type a command…')}<kbd>Ctrl K</kbd></button>
        <button className="icon densityButton" type="button" aria-pressed={compact} onClick={toggleCompact} title={t('Widok kompaktowy','Compact view')} aria-label={t('Widok kompaktowy','Compact view')}><Columns3/></button>
        <button className="icon bell" onClick={()=>go('events')} title={t('Zdarzenia','Events')} aria-label={t('Nieprzeczytane zdarzenia','Unread events')+' '+unread}><Bell/>{unread>0&&<b>{unread>99?'99+':unread}</b>}</button>
        <button className="icon" data-action="pause" disabled={!s} onClick={()=>setPaused(v=>!v)} aria-label={pauseAction} title={pauseAction}>{paused?<Play/>:<Pause/>}</button>
      </header>
      <article key={page}>
        <div className="intro"><div><h1 ref={pageTitle} tabIndex={-1}>{t(active[2],active[3])}</h1>
          <div className="subtitle"><span className={'indicator '+(error||paused?'inactive':'')}><i/>{status}</span>
          {s&&<><time>{clock(s.point.at)}</time><span>·</span><span>{core?.cadence??interval} s{(core?.eco??eco)?' · ECO':''}</span></>}</div></div>
          {s&&page==='network'&&<div className="controls"><select aria-label={t('Interfejs','Interface')} value={adapter} onChange={e=>setAdapter(e.target.value)}>
            <option value="">{t('Wszystkie interfejsy','All interfaces')}</option>
            {adapter&&!s.adapters.some(a=>a.name===adapter)&&<option value={adapter}>{adapter} · {t('odłączony','disconnected')}</option>}
            {s.adapters.map(a=><option key={a.name}>{a.name}</option>)}</select>
            <button className="action" disabled={exporting||!selected.length} onClick={()=>save(selected.filter(p=>p.at>=s.point.at-range*1000))}><Download/>CSV</button></div>}
          {page==='dashboard'&&s&&<span className="os">{s.os}</span>}
          {s&&(page==='system'||page==='connections'||page==='map')&&
            <span className="os">{t('Odczyt procesów i TCP','Process and TCP snapshot')} · {clock(s.inventory_at)}</span>}
        </div>
        {page!=='ip'&&error&&<div className="warning" role="alert"><CircleAlert/><div>{t('Odczyt przerwany. ','Sampling interrupted. ')}{error}</div><button onClick={()=>{setPaused(false);retryNow()}}><RotateCw/>{t('Ponów','Retry')}</button></div>}
        {page!=='ip'&&s?.errors.length?<div className="warning"><CircleAlert/><div><button onClick={()=>setDetail(v=>!v)}>{t('Część danych jest niedostępna','Some data is unavailable')} ({s.errors.length}) · {detail?t('Ukryj','Hide'):t('Szczegóły','Details')}</button>{detail&&s.errors.map((e,i)=><p key={i}>{e}</p>)}</div></div>:null}
        {page!=='ip'&&!s&&!error&&<div className="empty"><LoaderCircle className="spin"/> {t('Odczyt liczników systemowych…','Reading system counters…')}</div>}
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
          {page==='connections'&&<Connections s={s} t={t} query={query} setQuery={setQuery} go={go}/>}
          {page==='app-traffic'&&<AppTraffic series={series} sample={s.app_traffic} t={t} go={go}/>}
          {page==='map'&&<Suspense fallback={<section className="card"><LoaderCircle/></section>}><LiveMap s={s} t={t} go={go}/></Suspense>}
          {page==='devices'&&<>
            {!profiles&&<div className="warning" role="alert">{t('Nie udało się odczytać oznaczeń. Zapis zablokowany.','Unreadable labels. Saving disabled.')}
              <button onClick={()=>{if(window.confirm(t('Usunąć nieczytelne oznaczenia?','Delete unreadable labels?')))storeLabels([])}}>{t('Wyczyść','Clear')}</button></div>}
            <Devices key={focus} session={session} lan={s.lan} t={t} profiles={profiles??[]} initial={query} focus={focus}
              save={saveLabel} clear={()=>storeLabels([])} connections={ip=>go('connections','ip:'+ip)}
              sampling={error?'unavailable':paused?'paused':'live'} notify={notify}
              macRegistry={macRegistry} importingRegistry={importingRegistry}
              importRegistry={importRegistry} clearRegistry={()=>setMacRegistry(new Map())}/>
          </>}
          {page==='diagnostics'&&<><Diagnostics s={s} t={t} go={go}/><DnsCard reading={dns} t={t}/></>}
          {page==='events'&&(query.startsWith('archive')
            ? <EventArchive key={query} t={t} days={days} revision={archiveRevision} failed={archiveError}
                go={go} notify={notify} initialDate={query.startsWith('archive:')?query.slice(8):undefined}/>
            : <Events session={session} t={t} go={go} profiles={profiles??[]} select={selectDevice}/>)} 
          {page==='history'&&<HistoryView key={query} initial={query} t={t} days={days} go={go} save={save} at={s.point.at} archiveRevision={archiveRevision} archiveError={archiveError} notify={notify}/>}
          {page==='reports'&&<Reports t={t} days={days} go={go} notify={notify} at={s.point.at}/>}

        </>}
        {page==='ip'&&<IpIntelligence key={query} initial={query} t={t} go={go}/>}
        {page==='protection'&&<Protection reading={audit} t={t} go={go} notify={notify}/>}
        {page==='analyst'&&<Suspense fallback={<section className="card"><LoaderCircle/></section>}><Analyst audit={audit.data} s={s} t={t}/></Suspense>}
        {page==='settings'&&<>
          <CoreControls t={t} interval={cfg.interval} eco={eco} onStatus={updateCore}/>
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
    <footer className="workspaceStatus" aria-label={t('Stan próbkowania','Sampling status')}>
      <span className={'footState '+(error||paused?'inactive':'')}><i/>{status}</span>
      <span className="footOpt">{(core?.eco??eco)?'ECO':'STD'} · {core?.cadence??interval} s</span>
      <span className="footOpt">{t('Odczyt','Sample')} <time>{s?clock(s.point.at):'—'}</time></span>
      <span className="footSpacer"/>
      <span className="statusRate"><b>RX</b> {speed(s?.point.down??null)}</span>
      <span className="statusRate"><b>TX</b> {speed(s?.point.up??null)}</span>
      <button onClick={openPalette} title={t('Nawigacja klawiaturą','Keyboard navigation')}><kbd>Ctrl K</kbd></button>
    </footer>
    {palette&&<CommandMenu t={t} search={search} update={setSearch} close={()=>setPalette(false)}
      items={commandItems.map(item=>({...item,run:()=>goFromPalette(item.run)}))}/>}
    {notice&&<div className="toast" role="status">{notice}<button className="icon" onClick={()=>notify('')}><X/></button></div>}
  </div>
}
const root=createRoot(document.getElementById('root')!)
void invoke<boolean>('start_eco').catch(()=>false).then(async startEco=>{
  const smokeTicks=await invoke<number|null>('smoke_ticks',{eco:startEco}).catch(()=>null)
  root.render(<App startEco={startEco} smokeTicks={smokeTicks}/>)
})
