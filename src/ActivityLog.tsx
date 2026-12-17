import { lazy, Suspense } from 'react'
const Atlas=lazy(()=>import('./Atlas').then(m=>({default:m.Atlas})))
import { useEffect, useRef, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { Clock, Database, Network, Search, ShieldCheck, Trash2, Waypoints, X } from 'lucide-react'
import { bytes } from './model'
import { clock, type L } from './charts'

type Usage={enabled:boolean;records:number;bytes:number;oldest:number|null}
type Peer={pid:number|null;process:string|null;remote:string;connections:number}
type Device={adapter:string;mac:string;ips:string[]}
type Minute={at:number;network_at:number;inventory_at?:number|null;tcp_complete:boolean;devices_complete:boolean;peers:Peer[];devices:Device[]}

export function HistoryPrivacy({t,at}:{t:L;at:number}){
  const [usage,show]=useState<Usage|null>(null)
  const [confirm,ask]=useState(false)
  const [busy,wait]=useState(false)
  const [error,setError]=useState('')
  const generation=useRef(0)
  const refresh=async(enabled?:boolean)=>{
    const current=++generation.current
    wait(true)
    try{
      const data=await invoke<Usage>(enabled===undefined?'context_usage':'set_context',enabled===undefined?{}:{enabled})
      if(current===generation.current){show(data);ask(false);setError('')}
    }catch(e){if(current===generation.current)setError(String(e))}
    finally{if(current===generation.current)wait(false)}
  }
  useEffect(()=>{
    if(!confirm&&!busy)void refresh()
  },[Math.floor(at/60000)])
  return <section className="card info privacy">
    <div className="title"><h2><Database/>{t('Szczegóły minutowe','Minute details')}<em>{usage?usage.enabled?t('Włączone','Enabled'):t('Wyłączone','Off'):'—'}</em></h2>
      {usage&&!confirm&&<button className="action" disabled={busy} data-detail-choice onClick={()=>ask(true)}>
        {usage.enabled?<Trash2/>:<ShieldCheck/>}{usage.enabled?t('Wyłącz i usuń','Turn off and delete'):t('Włącz…','Enable…')}</button>}
    </div>
    <p>{t('Opcjonalny zapis na maksymalnie 24 godziny. Obejmuje nazwy procesów, PID, zdalne adresy i porty zestawionych połączeń TCP oraz adresy IP, MAC i interfejsy urządzeń widzianych przez system. Dane zostają w lokalnej bazie SQLite bez osobnego szyfrowania. Nie trafiają do raportów.','Optional storage for up to 24 hours. Includes process names, PIDs, remote addresses and ports of established TCP connections, and IPs, MACs and adapters of devices observed by the OS. Stored in local SQLite without separate encryption. Excluded from reports.')}</p>
    <p>{t('Do 24 grup połączeń i 24 urządzeń w próbce. Limit 24 KiB na próbkę. Starsze wpisy są niedostępne i usuwane podczas pracy lub przy następnym uruchomieniu.','Up to 24 connection groups and 24 devices per sample, capped at 24 KiB. Expired entries are inaccessible and pruned during use or on the next launch.')}</p>
    {usage?.enabled&&<div className="noticeActions">
      <Clock/>{usage.records} · {bytes(usage.bytes)} {t('danych','of payload')}
      {usage.oldest&&<span>{t('Od ','Since ')}{new Date(usage.oldest).toLocaleString()}</span>}
    </div>}
    {confirm&&usage&&<div className="confirm">
      <p>{usage.enabled?t('Wyłączyć zapisywanie i usunąć wszystkie zapisane szczegóły? Pomiary zbiorcze zostaną.','Disable and delete all saved details? Aggregate metrics will remain.'):
        t('Zapisywać te dane lokalnie od kolejnej próbki? Mogą ujawnić informacje o Twojej aktywności.','Store these details locally starting at the next sample? They can reveal your activity.')}</p>
      <button className="action" data-detail-confirm disabled={busy} onClick={()=>refresh(!usage.enabled)}>{usage.enabled?t('Usuń szczegóły','Delete details'):t('Potwierdzam zapis','Confirm storage')}</button>
      <button className="action" disabled={busy} onClick={()=>ask(false)}>{t('Anuluj','Cancel')}</button>
    </div>}
    {!!error&&<p role="alert">{error} <button className="link" onClick={()=>refresh()}>{t('Ponów','Retry')}</button></p>}
  </section>
}

export function MinuteView({at,t,close}:{at:number;t:L;close:()=>void}){
  const [data,setData]=useState<Minute|null>()
  const [error,setError]=useState('')
  const [map,showMap]=useState(false)
  const [q,setQ]=useState('')
  const ref=useRef<HTMLElement>(null)
  useEffect(()=>{
    let cancelled=false
    ref.current?.scrollIntoView({block:'start'})
    invoke<Minute|null>('read_context',{at}).then(v=>{if(!cancelled)setData(v)}).catch(e=>{if(!cancelled)setError(String(e))})
    // Never leave an expired view open in the current window.
    const expiry=window.setTimeout(()=>{cancelled=true;setData(null)},Math.max(0,at+86400000-Date.now()))
    return ()=>{cancelled=true;window.clearTimeout(expiry)}
  },[at])
  const match=(...words:unknown[])=>words.join(' ').toLowerCase().includes(q.trim().toLowerCase())
  const peers=data?.peers.filter(p=>match(p.process,p.pid,p.remote))??[]
  const nodes=data?.devices.filter(d=>match(d.adapter,d.mac,...d.ips))??[]
  return <section ref={ref} className="card info minuteView">
    <div className="title"><h2><Clock/>{new Date(at).toLocaleString()}</h2>
      <button className="icon" aria-label={t('Zamknij szczegóły','Close details')} onClick={close}><X/></button></div>
    {error?<p role="alert">{error}</p>:data===undefined?<p>{t('Odczyt…','Loading…')}</p>:!data?<p>{t('Brak zapisanych szczegółów. Opcję można włączyć w Ustawieniach. Dane wygasają po 24 godzinach.','No saved details. You can enable this in Settings. Entries expire after 24 hours.')}</p>:<>
      <p>{t('To pojedyncza obserwacja. Nie obejmuje wszystkich połączeń między próbkami. Liczba połączeń nie określa transferu programu.','A single observation can miss connections between samples. A connection count does not measure application bandwidth.')}</p>
      <button className="action" data-past-map aria-expanded={map} onClick={()=>showMap(!map)}>{map?t('Ukryj mapę','Hide map'):t('Zobacz mapę próbki','Show sample map')}</button>
      {map&&<Suspense fallback={<p>…</p>}><Atlas t={t} peers={data.peers} partial={!data.tcp_complete}/></Suspense>}
      <label className="filter"><Search/><input type="search" value={q} placeholder={t('Proces, PID, adres lub karta','Process, PID, address or adapter')} onChange={e=>setQ(e.target.value)}/></label>
      <div className="split">
        <div><h2><Waypoints/>TCP<em>{peers.length}</em>{data.inventory_at!=null&&<time>{clock(data.inventory_at)}</time>}</h2>
          {!data.tcp_complete&&<p>{t('Niepełny odczyt lub limit wpisów.','Partial reading or truncated list.')}</p>}
          {!peers.length&&<p>{t('Brak pasujących wpisów.','No matching entries.')}</p>}
          {peers.map((p,i)=><div className="historic" key={i}><b>{p.process??'—'} · PID {p.pid??'—'}</b><span>×{p.connections}</span>
            <code>{p.remote}</code></div>)}
        </div><div><h2><Network/>{t('Urządzenia','Devices')}<em>{nodes.length}</em><time>{clock(data.network_at)}</time></h2>
          {!data.devices_complete&&<p>{t('Niepełny odczyt lub limit wpisów.','Partial reading or truncated list.')}</p>}
          {!nodes.length&&<p>{t('Brak pasujących wpisów.','No matching entries.')}</p>}
          {nodes.map((d,i)=><div key={i} className="historic"><b>{d.adapter}</b><span>{d.mac}</span><code>{d.ips.join(' · ')}</code></div>)}
        </div>
      </div>
    </>}
  </section>
}
