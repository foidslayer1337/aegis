import { EventArchive } from './EventArchive'
import { MinuteView } from './ActivityLog'
import { periods, labelSlot } from './periods'
import { matchesEndpoint } from './lan'
import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { ArrowDownLeft, ArrowUpRight, ArrowUpRight as Open, CircleHelp, Cpu, Database, Download, EthernetPort, Gauge, HardDrive, History, Layers, ListFilter, MemoryStick, Network, Search, Settings2, Thermometer, Waypoints } from 'lucide-react'
import { activity, bytes, daySpan, percent, speed, today, uptime, type Maybe, type Point, type Snapshot, type Socket, type validSettings } from './model'
import { Spark, clock, type L } from './charts'

type Base = {s:Snapshot; t:L}
export type Page='dashboard'|'system'|'network'|'app-traffic'|'connections'|'map'|'ip'|'devices'|'diagnostics'|'protection'|'events'|'history'|'reports'|'analyst'|'settings'
export type Go=(page:Page,query?:string)=>void
type Settings=ReturnType<typeof validSettings>
export function Metrics({s,t,data,eco}:Base&{data:Point[];eco:boolean}) {
  const values=[
    {key:'cpu',name:'CPU',Icon:Cpu,hint:s.model},
    {key:'ram',name:'RAM',Icon:MemoryStick,hint:bytes(s.used)+' / '+bytes(s.memory)},
    {key:'gpu',name:'GPU',Icon:Gauge,hint:t('Najbardziej obciążony silnik GPU lub karta DRM','Busiest GPU engine or DRM card')},
    {key:'established',name:t('Połączenia TCP','TCP connections'),Icon:Waypoints,hint:'ESTABLISHED'}
  ] as const
  return <div className="metrics">{values.map(({key,name,Icon,hint})=>{
    const v=s.point[key], tail=eco?[]:data.slice(-42).map(p=>p[key])
    return <section key={key} className={'card metric '+key} title={hint}><div><Icon/>{name}</div>
      <strong>{key==='established'?v??'—':percent(v)}</strong>
      {v===null?<small>{data.length===1&&key!=='established'?t('Pierwszy odczyt','First sample'):t('Brak odczytu','Unavailable')}</small>:eco?null:<Spark values={tail} cap={key==='established'?Math.max(1,...tail.map(x=>x??0))*1.12:100}/>}</section>
  })}</div>
}

export function Apps({s,t,go}:Base&{go:Go}){
  const list=activity(s.sockets,s.processes).slice(0,5)
  return <section className="card apps"><div className="title"><h2><Layers/>{t('Aplikacje','Applications')}</h2><button className="icon" aria-label={t('Pokaż połączenia','Show connections')} onClick={()=>go('connections')}><Open/></button></div>
    <p>{t('Według liczby zestawionych połączeń TCP','By established TCP connection count')}</p>
    {!list.length&&<p className="empty">{s.point.established===null?t('Brak odczytu TCP','TCP unavailable'):t('Brak aktywnych połączeń TCP','No established TCP connections')}</p>}
    {list.map(([name,count])=><button className="appRow" key={name} onClick={()=>go('connections',name)}>
      <span className="monogram">{name.charAt(0).toUpperCase()}</span><div><div className="row"><b>{name}</b><span>{count}</span></div><div className="bar"><i style={{width:100*count/list[0][1]+'%'}}/></div></div>
    </button>)}
  </section>
}

export function Adapters({s,t,choose,compact=false}:Base&{choose:(name:string)=>void;compact?:boolean}) {
  const sorted=[...s.adapters].sort((a,b)=>Number(!!b.ips.length)-Number(!!a.ips.length)||b.received-a.received)
  return <section className="card table"><div className="title"><h2><EthernetPort/>{t('Interfejsy sieciowe','Network interfaces')}<em>{sorted.length}</em></h2>
      {compact&&<button className="link" onClick={()=>choose('')}>{t('Wszystkie','View all')}<Open/></button>}</div>
    <div className="scroll"><table><thead><tr><th>{t('Karta','Adapter')}</th><th>IP</th><th><ArrowDownLeft/>{t('Pobieranie','Download')}</th><th><ArrowUpRight/>{t('Wysyłanie','Upload')}</th>{!compact&&<><th>RX</th><th>TX</th></>}</tr></thead>
      <tbody>{sorted.slice(0,compact?3:undefined).map(a=><tr key={a.name}><td><button className="plain" onClick={()=>choose(a.name)}>{a.name}</button></td><td className="mono">{compact?a.ips[0]??'—':a.ips.join(' · ')||'—'}</td>
        <td>{speed(a.rates?.[0]??null)}</td><td>{speed(a.rates?.[1]??null)}</td>{!compact&&<><td>{bytes(a.received)}</td><td>{bytes(a.sent)}</td></>}</tr>)}</tbody>
    </table></div>{!sorted.length&&<p className="empty">{t('Brak dostępnych interfejsów','No interfaces available')}</p>}
  </section>
}

function Filter({query,setQuery,t}:{query:string;setQuery:(s:string)=>void;t:L}) {
  return <label className="filter"><Search/><input placeholder={t('Filtruj wyniki…','Filter results…')} type="search" value={query} onChange={e=>setQuery(e.target.value)}/></label>
}

function Pager({page,setPage,total}:{page:number;setPage:(n:number)=>void;total:number}){
  const count=Math.ceil(total/50)
  return count<=1?null:<div className="pager"><button disabled={page<=0} onClick={()=>setPage(page-1)}>←</button>{page+1} / {count}<button disabled={page+1>=count} onClick={()=>setPage(page+1)}>→</button></div>
}
type SearchProps={query:string;setQuery:(q:string)=>void}
export function SystemPanel({s,t,go,query,setQuery}:Base&SearchProps&{go:Go}){
  const [sort,setSort]=useState<'cpu'|'memory'|'pid'>('memory')
  const [index,setIndex]=useState(0)
  const term=query.trim().toLowerCase()
  const rows=s.processes.filter(p=>term.startsWith('pid:')?String(p.pid)===term.slice(4):(p.name+' '+p.pid).toLowerCase().includes(term)).sort((a,b)=>(b[sort]??-1)-(a[sort]??-1))
  const page=Math.min(index,Math.max(0,Math.ceil(rows.length/50)-1))
  return <>
    <div className="split"><section className="card info"><h2><Cpu/>{s.model||'CPU'}</h2><p>{s.os} · {s.cores} {t('wątków','threads')}</p><p>{t('Czas pracy','Uptime')} · {uptime(s.uptime)}</p><p>RAM · {bytes(s.used)} / {bytes(s.memory)}</p>
      <h2><Thermometer/>{t('Czujniki','Sensors')}</h2>{!s.sensors.length&&<p>{t('Brak dostępnych czujników temperatury.','No temperature sensors available.')}</p>}{s.sensors.map(([name,temp],i)=><p key={i}>{name} · {temp.toFixed(1)} °C</p>)}</section>
      <section className="card info"><h2><HardDrive/>{t('Dyski','Storage')}</h2>{!s.disks.length&&<p>—</p>}{s.disks.map(([name,total,free],i)=><div key={i}><p className="row"><b>{name}</b>{bytes(total-free)} / {bytes(total)}</p><div className="bar"><i style={{width:100*(1-free/total)+'%'}}/></div></div>)}</section></div>
    <section className="card table processTable"><div className="title"><h2><Layers/>{t('Procesy','Processes')}<em>{rows.length}</em></h2><Filter query={query} setQuery={q=>{setQuery(q);setIndex(0)}} t={t}/></div>
      <div className="scroll" tabIndex={0} role="region" aria-label={t('Tabela procesów','Process table')}><table><thead><tr><th scope="col">{t('Nazwa','Name')}</th>{(['pid','cpu','memory'] as const).map(col=><th key={col} scope="col" aria-sort={sort===col?'descending':'none'}><button className="plain" onClick={()=>{setSort(col);setIndex(0)}}>{col==='memory'?'RAM':col.toUpperCase()}{sort===col?' ↓':''}</button></th>)}<th>{t('Uruchomiono','Started')}</th></tr></thead>
      <tbody>{rows.slice(page*50,page*50+50).map(p=><tr key={p.pid}><td><button className="plain" onClick={()=>go('connections','pid:'+p.pid)}>{p.name||'—'}</button></td><td>{p.pid}</td><td>{percent(p.cpu)}</td><td>{bytes(p.memory)}</td><td>{p.started?new Date(p.started*1000).toLocaleString():'—'}</td></tr>)}</tbody></table></div>
      <Pager page={page} setPage={setIndex} total={rows.length}/>
    </section>
  </>
}

function observationTime(ms:number|undefined) {
  if(ms===undefined)return '—'
  const seconds=Math.floor(ms/1000)
  if(seconds<60)return seconds+' s'
  const minutes=Math.floor(seconds/60)
  if(minutes<60)return minutes+' min '+seconds%60+' s'
  return Math.floor(minutes/60)+' h '+minutes%60+' min'
}

export function Connections({s,t,query,setQuery,go}:Base&SearchProps&{go:Go}){
  const [kind,setKind]=useState('all')
  const [index,setIndex]=useState(0)
  const names=new Map(s.processes.map(p=>[p.pid,p.name]))
  const name=(r:Socket)=>r.pid==null?'—':names.get(r.pid)||('PID '+r.pid)
  const rows=s.sockets.filter(r=>{
    const search=query.toLowerCase().trim()
    const match=search.startsWith('ip:')||search.startsWith('local:')?matchesEndpoint(r,search):
      search.startsWith('pid:')?String(r.pid)===search.slice(4):[name(r),r.pid,r.local,r.remote,r.protocol,r.state].join(' ').toLowerCase().includes(search)
    return match&&(kind==='all'||r.state===kind||r.protocol===kind)
  }).sort((a,b)=>Number(b.state==='ESTABLISHED')-Number(a.state==='ESTABLISHED')||name(a).localeCompare(name(b)))
  const page=Math.min(index,Math.max(0,Math.ceil(rows.length/50)-1))
  return <section className="card table socketTable"><div className="title"><h2><Network/>{t('Gniazda','Sockets')}<em>{rows.length}</em></h2>
    <div className="controls"><Filter query={query} setQuery={q=>{setQuery(q);setIndex(0)}} t={t}/>
      <select aria-label={t('Protokół lub stan','Protocol or state')} value={kind} onChange={e=>{setKind(e.target.value);setIndex(0)}}><option value="all">{t('Wszystkie','All')}</option>{['TCP','UDP','LISTEN','ESTABLISHED'].map(v=><option key={v}>{v}</option>)}</select></div></div>
    <p className="note">{t('LISTEN oznacza lokalny nasłuch. UDP może nie mieć zdalnego adresu. Brak PID wynika m.in. z ograniczeń uprawnień.','LISTEN indicates a local listener. UDP may have no peer. Permissions can limit PID visibility.')}</p>
    <p className="note">{t('Czas obserwacji TCP jest liczony od pierwszej próbki w bieżącym ciągu odczytów. W trybie okna wznowienie po pauzie zaczyna pomiar od zera.','TCP observation time starts at the first sample in the current run of readings. In window mode, resuming after a pause starts a new measurement.')}</p>
    <div className="scroll" tabIndex={0} role="region" aria-label={t('Tabela gniazd','Socket table')}><table><thead><tr>{[t('Proces','Process'),'PID',t('Protokół','Protocol'),t('Lokalny','Local'),t('Zdalny','Remote'),t('Stan','State'),t('Czas obserwacji','Observed for')].map(h=><th key={h} scope="col">{h}</th>)}</tr></thead>
    <tbody>{rows.slice(page*50,page*50+50).map((r,i)=>{
      const { remote }=r
      return <tr key={i}><td>{name(r)}</td><td>{r.pid??'—'}</td><td>{r.protocol}</td><td className="mono">{r.local}</td>
        <td className="mono">{remote?<button className="plain" data-inspect-ip title={t('Sprawdź IP','Inspect IP')}
          aria-label={t('Sprawdź IP ','Inspect IP ')+remote} onClick={()=>go('ip',remote)}>{remote} <Open/></button>:'—'}</td>
        <td><span className={r.state==='ESTABLISHED'?'ok':''}>{r.state}</span></td>
        <td className="mono" data-observed-ms={r.observed_ms}>{observationTime(r.observed_ms)}</td></tr>
    })}</tbody></table></div>
    {!rows.length&&<p className="empty">{t('Brak wyników','No results')}</p>}
    <Pager page={page} setPage={setIndex} total={rows.length}/>
  </section>
}

export function HistoryView({initial,t,days,go,save,at,archiveRevision,archiveError,notify}:{
  initial:string;t:L;days:Maybe;go:Go;save:(points:Point[])=>void;at:number
  archiveRevision:number;archiveError:boolean;notify:(msg:string)=>void
}){
  const jump=/^\d{10,13}[hd]$/.test(initial)?new Date(Number(initial.slice(0,-1))):null
  const [date,setDate]=useState(()=>jump?new Date(+jump-jump.getTimezoneOffset()*60000).toISOString().slice(0,10):today())
  const [start,choose]=useState(jump&&initial.endsWith('h')?String(+jump):'')
  const hours=periods(date,1)
  const slot=hours.find(h=>String(h.start)===start)
  const range=slot?{from:slot.start,until:slot.end}:daySpan(date)
  const [detail,selectDetail]=useState<number|null>(null)
  const [points,setPoints]=useState<Point[]>([])
  const [error,setError]=useState('')
  const [page,setPage]=useState(0)
  const minute=Math.floor(at/60000)
  useEffect(()=>{
    let cancelled=false
    setError('')
    if(!date||!days)return
    invoke<Point[]>('history',range).then(v=>{if(!cancelled)setPoints(v)}).catch(e=>{if(!cancelled)setError(String(e))})
    return ()=>{cancelled=true}
  },[date,days,minute,start])
  return <>
    {detail!==null&&days!==0&&days!==null&&<MinuteView key={detail} t={t} at={detail} close={()=>selectDetail(null)}/>}
    <section className="card table hourDetails"><div className="title"><h2><History/>{t('Pomiary minutowe','Minute samples')}</h2>
    <div className="controls">{!!days&&<><input aria-label={t('Data','Date')} type="date" max={today()} value={date} onChange={e=>{setDate(e.target.value);choose('');setPoints([]);setPage(0);selectDetail(null)}}/>
        <select data-history-hour aria-label={t('Godzina','Hour')} value={start} onChange={e=>{choose(e.target.value);setPoints([]);setPage(0);selectDetail(null)}}>
          <option value="">{t('Cały dzień','All day')}</option>
          {hours.map(h=><option key={h.start} value={h.start}>{labelSlot(h,true,hours.length!==24)}</option>)}
        </select></>}
      <button className="action" disabled={!points.length||!!error} onClick={()=>save([...points].reverse())}><Download/>CSV</button></div></div>
    {!!days&&<p className="note">{t('Kliknij czas próbki, aby sprawdzić, czy zapisano szczegóły.','Select a sample time to check for saved details.')}</p>}
    {!days?<div className="empty"><p>{days===0?t('Historia jest wyłączona.','History is off.'):t('Brak dostępu do bazy.','Storage is unavailable.')}</p><button className="action" onClick={()=>go('settings')}><Settings2/>{t('Ustawienia','Settings')}</button></div>:error?<p role="alert">{error}</p>:points.length?<><div className="scroll"><table><thead><tr>{[t('Czas','Time'),'CPU','RAM','GPU','RX','TX','TCP'].map(v=><th key={v}>{v}</th>)}</tr></thead>
    <tbody>{points.slice(page*50,page*50+50).map(p=><tr key={p.at}><td><button className="plain" data-read-minute onClick={()=>selectDetail(p.at)}>{clock(p.at)}</button></td><td>{percent(p.cpu)}</td><td>{percent(p.ram)}</td><td>{percent(p.gpu)}</td><td>{speed(p.down)}</td><td>{speed(p.up)}</td><td>{p.established??'—'}</td></tr>)}</tbody></table></div><Pager page={page} setPage={setPage} total={points.length}/></>:<p className="empty">{t('Brak zapisanych próbek z tego okresu.','No samples in this period.')}</p>}
  </section>
  {!!days&&date&&<EventArchive t={t} days={days} revision={archiveRevision} failed={archiveError}
     range={range} go={go} notify={notify} initialDate={date}/>}
  </>
}

export function Preferences({t,days,configure,cfg,setCfg,notify}:{t:L;days:Maybe;configure:(n:number)=>Promise<void>;cfg:Settings;setCfg:(s:Settings)=>void;notify:(s:string)=>void}){
  const [pending,setPending]=useState<Maybe>(null)
  const [busy,setBusy]=useState(false)
  const apply=async(n:number)=>{
    setBusy(true)
    try{await configure(n);setPending(null)}catch(e){notify(String(e))}finally{setBusy(false)}
  }
  return <div className="split"><section className="card prefs">
    <h2><ListFilter/>{t('Wygląd i wydajność','Appearance and performance')}</h2>
    <label>{t('Język','Language')}<select value={cfg.en?'en':'pl'} onChange={e=>setCfg({...cfg,en:e.target.value==='en'})}><option value="pl">Polski</option><option value="en">English</option></select></label>
    <label>{t('Akcent','Accent')}<select value={cfg.color} onChange={e=>setCfg({...cfg,color:e.target.value})}><option value="jade">{t('Szmaragd','Emerald')}</option><option value="ice">{t('Błękit','Ice blue')}</option></select></label>
    <label>{t('Odświeżanie','Refresh interval')}<select value={cfg.interval} onChange={e=>setCfg({...cfg,interval:Number(e.target.value)})}>{[2,5,10].map(v=><option key={v} value={v}>{v} s</option>)}</select></label>
    <label>{t('Ogranicz ruch','Reduce motion')}<input type="checkbox" checked={cfg.quiet} onChange={e=>setCfg({...cfg,quiet:e.target.checked})}/></label>
    <label>{t('Tryb oszczędny','Eco mode')}<input data-eco type="checkbox" checked={cfg.eco} onChange={e=>setCfg({...cfg,eco:e.target.checked})}/></label>
    <p>{t('ECO wyłącza miniwykresy i animacje. Odstęp między odczytami wynosi co najmniej 5 s. Ukryte okno próbuje odczytu co 20 s. Wznowienie lub zmiana interwału zeruje wykres.','Eco disables mini charts and motion and waits at least 5 seconds between readings. Hidden windows request a reading every 20 seconds. Resuming or changing intervals resets the graph.')}</p>
    <label>{t('Ikona w zasobniku','System tray icon')}<input data-tray type="checkbox" checked={cfg.tray} onChange={e=>setCfg({...cfg,tray:e.target.checked,closeToTray:e.target.checked&&cfg.closeToTray})}/></label>
    <label>{t('Zachowaj okno po naciśnięciu ×','Keep window on close')}<input data-close-to-tray type="checkbox" disabled={!cfg.tray} checked={cfg.closeToTray} onChange={e=>setCfg({...cfg,closeToTray:e.target.checked})}/></label>
    {cfg.tray&&<p>{t('Po włączeniu tej opcji × ukrywa okno w zasobniku na Windowsie i minimalizuje je na Linuksie. W menu ikony wybierz „Pokaż AEGIS”, aby wrócić, lub „Zakończ interfejs”, aby go zamknąć.',
      'With this option on, × hides the window in the Windows tray or minimizes it on Linux. Choose “Open AEGIS” to restore it or “Quit desktop” to close it.')}</p>}
    </section><div className="stack"><section className="card prefs"><h2><Database/>{t('Dane lokalne','Local data')}</h2>
    <label>{t('Historia pomiarów','Measurement history')}<select disabled={days===null||busy} value={days??''} onChange={e=>{const n=Number(e.target.value);if(n<(days??0))setPending(n);else void apply(n)}}>
      {days===null&&<option value="">—</option>}{[0,1,7,30].map(v=><option key={v} value={v}>{v===0?t('Wyłączona','Off'):v===1?t('1 dzień','1 day'):v+t(' dni',' days')}</option>)}</select></label>
    {pending!==null&&<div className="confirm"><p>{pending===0?t('Wyłączyć historię i usunąć pomiary, szczegóły oraz archiwum zdarzeń?','Turn history off and delete samples, details and the event archive?'):t('Usunąć wpisy i pomiary starsze niż wybrany okres?','Delete older entries and samples?')+' ('+pending+' d)'}</p>
    <button className="action" disabled={busy} onClick={()=>void apply(pending)}>{t('Potwierdź','Confirm')}</button> <button className="action" onClick={()=>setPending(null)}>{t('Anuluj','Cancel')}</button></div>}
    <p>{t('SQLite przechowuje maksymalnie jedną próbkę na minutę. Zapis obejmuje czas, CPU, RAM, GPU, transfer, zaobserwowane przyrosty liczników i liczbę połączeń TCP. Historia zbiorcza pomija IP i nazwy aplikacji. Archiwum urządzeń ma własną retencję w widoku Urządzenia.',
      'SQLite stores at most one sample per minute with time, CPU, RAM, GPU, rates, observed bytes and TCP count. The aggregate history omits IPs and application names. The device archive has its own retention in the Devices view.')}</p></section>
    <section className="card prefs"><h2><CircleHelp/>{t('Jak czytać dane','Reading the data')}</h2>
    <p>{t('Kreska oznacza brak pomiaru. GPU to najbardziej obciążony silnik Windows lub obsługiwana karta DRM w Linuksie. CPU procesów jest przeliczane względem całego procesora.','A dash means unavailable. GPU shows the busiest Windows engine or supported Linux DRM device. Process CPU is normalized across logical cores.')}</p>
    <p>{t('Ctrl + K otwiera wyszukiwarkę. Spacja wstrzymuje pomiar w trybie okna lub podgląd podczas pracy w tle.','Ctrl + K opens search. Press Space to pause sampling in window mode or pause the display in background mode.')}</p></section></div></div>
}
