import { useRef, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { Bell, BellOff, Timer, Gauge, Send, Moon, ShieldCheck } from 'lucide-react'
import { clock, type L } from './charts'
import { rulesKey, normalize, silence, shouldSend, kinds, sensors, unit, steps, type Rules, type Kind } from './alerts'
import type { Change,Profile } from './lan'
import type { Audit } from './review'
import { summarize } from './review'
import type { Go } from './views'

export const names=(t:L):Record<Kind,string>=>({
  appeared:t('Nowy wpis urządzenia','New device entry'),
  returned:t('Ponowny wpis urządzenia','Returning device'),
  gateway:t('Zmiana trasy domyślnej','Default route change'),
  listener:t('Nowy nasłuch TCP','New TCP listener'),
  cpu:t('Wysokie użycie CPU','High CPU usage'),
  ram:t('Wysokie użycie RAM','High RAM usage'),
  down:t('Próg pobierania','Download threshold'),
  up:t('Próg wysyłania','Upload threshold')
})

export function useNotices(t:L,english:boolean,profiles:Profile[],notify:(s:string)=>void){
  const [rules,setRules]=useState(()=>{
    try{return normalize(JSON.parse(localStorage.getItem(rulesKey)??'{}'))}
    catch{return normalize(null)}
  })
  const [failure,setFailure]=useState('')
  const last=useRef<number|null>(null)
  const update=(patch:Partial<Rules>)=>{
    const value=normalize({...rules,...patch})
    setRules(value)
    try{localStorage.setItem(rulesKey,JSON.stringify(value))}
    catch{notify(t('Ustawienia zmieniono tylko na tę sesję.','Changes apply to this session only.'))}
  }
  const restore=(incoming:Rules)=>{
    const value=normalize(incoming)
    localStorage.setItem(rulesKey,JSON.stringify(value))
    setRules(value)
  }
  const send=async(test:boolean)=>{
    if(!rules.enabled)return
    last.current=Date.now()
    try{
      await invoke('notify_local',{english,test})
      setFailure('')
      if(test)notify(t('System przyjął test. Sprawdź centrum powiadomień.','Test submitted. Check your notification center.'))
    }catch(e){
      const error=String(e)==='cooldown'?t('Odczekaj 12 sekund przed kolejną próbą.','Wait 12 seconds before retrying.'):
        t('System nie przyjął powiadomienia. Dziennik działa nadal.','Notification unavailable. Events are still recorded.')+' ('+String(e)+')'
      setFailure(error);notify(error)
    }
  }
  const onChanges=(entries:Change[])=>{
    if(shouldSend(entries,rules,profiles,Date.now(),last.current))void send(false)
  }
  return {rules,update,restore,send,onChanges,failure}
}

type Controls=ReturnType<typeof useNotices>
export function Notices({controls,t,at}:{controls:Controls;t:L;at:number}){
  const {rules:r,update,send,failure}=controls
  const muted=silence(r,at)
  const hours=Array.from({length:24},(_,n)=><option key={n} value={n}>{String(n).padStart(2,'0')}:00</option>)
  const labels=names(t)
  return <div className="split notices">
    <section className="card prefs">
      <h2><Bell/>{t('Powiadomienia systemowe','Desktop notifications')}</h2>
      <label>{t('Włącz powiadomienia','Enable notifications')}<input data-notify type="checkbox" checked={r.enabled} onChange={e=>update({enabled:e.target.checked})}/></label>
      <p>{t('System dostaje ogólny komunikat bez IP i nazw. Maksymalnie jeden automatyczny komunikat na minutę. Źródła i dowody zostają w dzienniku sesji.','The OS receives a generic message without IPs or names, at most once per minute. Evidence stays in the session log.')}</p>
      {r.enabled&&<>
        <div className="noticeActions">
          <button data-notice-test className="action" onClick={()=>send(true)}><Send/>{t('Wyślij test','Send test')}</button>
          <button className="action" data-snooze onClick={()=>update({mutedUntil:muted==='snooze'?0:Date.now()+3600000})}>
            <Timer/>{muted==='snooze'?t('Wznów','Resume'):t('Wycisz na 1 h','Mute for 1 h')}</button></div>
        {!!failure&&<p role="alert">{failure}</p>}
        {muted&&<p className="ok"><BellOff/> {muted==='snooze'?t('Wyciszono do ','Muted until ')+clock(r.mutedUntil):t('Trwają godziny ciszy','Quiet hours active')}</p>}
        <label>{t('Pomiń zaufane urządzenia','Skip trusted devices')}<input type="checkbox" checked={r.skipTrusted} onChange={e=>update({skipTrusted:e.target.checked})}/></label>
        <label><span><Moon/> {t('Godziny ciszy','Quiet hours')}</span><input data-night type="checkbox" checked={r.quiet} onChange={e=>update({quiet:e.target.checked})}/></label>
        {r.quiet&&<div className="noticeActions">
          <select aria-label={t('Od godziny','From hour')} value={r.from} onChange={e=>update({from:Number(e.target.value)})}>{hours}</select> —
          <select aria-label={t('Do godziny','Until hour')} value={r.until} onChange={e=>update({until:Number(e.target.value)})}>{hours}</select>
          {r.from===r.until&&<span>24 h</span>}</div>}
        <p>{t('Czas lokalny. Test ręczny pomija harmonogram. System może wyciszyć lub odroczyć komunikat.','Local time. Manual tests ignore the schedule. The OS may silence or delay a notification.')}</p>
      </>}
    </section>
    <div className="stack">
      <section className="card prefs">
        <h2><Gauge/>{t('Progi ostrzeżeń','Alert thresholds')}</h2>
        {sensors.map(key=><label key={key}>{labels[key]}
          <select data-sensor={key} value={r.limits[key]} onChange={e=>update({limits:{...r.limits,[key]:Number(e.target.value)}})}>
            {steps[key].map(n=><option key={n} value={n}>{n?n+' '+unit(key):t('Wyłączony','Off')}</option>)}
          </select></label>)}
        <p>{t('Zdarzenie po trzech kolejnych pomiarach na poziomie progu lub wyżej. Kolejne po spadku poniżej 90% progu i ponownym przekroczeniu. Transfer obejmuje sumę kart, także VPN.','Events require three consecutive readings at or above the threshold. They rearm below 90% of the threshold. Traffic sums all adapters including VPNs.')}</p>
      </section>
      {r.enabled&&<section className="card prefs">
        <h2><Bell/>{t('Kategorie powiadomień','Notification categories')}</h2>
        {kinds.map(key=><label key={key}>{labels[key]}<input data-kind={key} type="checkbox" checked={r.kinds.includes(key)}
          onChange={e=>update({kinds:e.target.checked?[...r.kinds,key]:r.kinds.filter(k=>k!==key)})}/></label>)}
        <p>{t('Te filtry dotyczą tylko powiadomień. Dziennik zachowuje wszystkie zaobserwowane zmiany.','These filters affect notifications only. The log retains all observed changes.')}</p>
      </section>}
    </div>
  </div>
}

export function Pulse({audit,log,t,go}:{audit:Audit|null;log:Change[];t:L;go:Go}){
  const summary=summarize(audit?.checks??[])
  const last=log[0]
  return <div className="pulse">
    <button className="card" onClick={()=>go('protection')}><ShieldCheck/><span>{t('Ochrona','Protection')}<b>{audit?summary.met+' / '+summary.total+' · '+t('sprawdzono ','verified ')+summary.verified:t('Sprawdź ustawienia','Check settings')}</b></span>
      {audit&&<time>{clock(audit.at)}</time>}</button>
    <button className="card" onClick={()=>go('events')}><Bell/><span>{t('Ostatnia zmiana','Latest change')}<b>{last?names(t)[last.kind]:t('Brak zdarzeń w tej sesji','No events this session')}</b></span>
      {last&&<time>{clock(last.at)}</time>}</button>
  </div>
}
