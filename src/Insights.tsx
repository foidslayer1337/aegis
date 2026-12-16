import { useState } from 'react'
import { ArrowRight, Bell, CircleAlert, CircleCheck, Network, Radar, Router, Stethoscope, Waypoints } from 'lucide-react'
import { clock, type L } from './charts'
import { diagnose, type Profile, type Session, type Change } from './lan'
import type { Snapshot } from './model'
import type { Go } from './views'

type Props={t:L; go:Go}
export function LanSummary({s,session,t,go}:Props&{s:Snapshot;session:Session}){
  const n=session.devices.filter(d=>d.present).length
  return <section className="card lanSummary">
    <button onClick={()=>go('devices')}><Radar/><span>{t('W tabeli sąsiadów','Neighbor devices')}</span><b>{s.lan.neighbors_ok?n:'—'}</b><ArrowRight/></button>
    <button onClick={()=>go('diagnostics')}><Router/><span>{t('Trasy domyślne','Default routes')}</span><b>{s.lan.routes_ok?s.lan.routes.length:'—'}</b><ArrowRight/></button>
    <button onClick={()=>go('events')}><Bell/><span>{t('Dziennik sesji','Session log')}</span><b>{session.log.length}</b><ArrowRight/></button>
  </section>
}

export function Diagnostics({s,t,go}:Props&{s:Snapshot}){
  const result=diagnose(s)
  const {routes,routes_ok,source,at,errors}=s.lan
  const [heading,body]={
    configured:[t('Wykryto adres IP i trasę domyślną','IP address and default route detected'),
      t('Jeśli strony się nie otwierają, sprawdź, czy problem występuje też na innym urządzeniu. Jeśli dotyczy tylko tego komputera, sprawdź konfigurację DNS i VPN.',
        'If websites fail to load, check another device. If only this computer is affected, review DNS and VPN settings.')],
    adapter:[t('Brak widocznych kart sieciowych','No visible adapters'),
      t('Sprawdź, czy karta jest włączona i rozpoznawana przez system.','Check whether your adapter is enabled and recognized by the OS.')],
    address:[t('Brak adresu IP','No IP address'),
      t('Sprawdź przewód lub połączenie Wi-Fi oraz ustawienia automatycznego pobierania adresu IP.','Check your cable or Wi-Fi connection and automatic IP address settings.')],
    local:[t('Tylko adresy łącza lokalnego','Only link-local addresses'),
      t('Jeśli oczekujesz dostępu do internetu, sprawdź, czy router przydziela adresy i czy inne urządzenia dostały adres IP.','If you expect internet access, check whether your router assigns addresses and other devices have received one.')],
    route:[t('Brak widocznej trasy domyślnej','No visible default route'),
      t('Sprawdź ustawienia bramy na używanej karcie. Sieci prywatne i VPN mogą korzystać z innych tras.','Check gateway settings on your active adapter. Private networks and VPNs may use other routes.')],
    unknown:[t('Niepełny odczyt konfiguracji','Incomplete configuration data'),
      t('Sprawdź szczegóły błędu. W Linuksie do odczytu tras potrzebne jest narzędzie ip.','Check the error details. Reading routes on Linux requires the ip utility.')]
  }[result]
  const Icon=result==='configured'?CircleCheck:CircleAlert
  return <>
    <section className="card info diagnosis">
      <div className="title"><h2><Icon/>{heading}</h2><time>{source} · {clock(at)}</time></div>
      <p>{body}</p>
      {!!errors.length&&<p>{errors.join(' · ')}</p>}
    </section>
    <section className="card table routes">
      <div className="title"><h2><Router/>{t('Trasy domyślne','Default routes')}<em>{routes.length}</em></h2>
      <button className="link" onClick={()=>go('devices')}>{t('Radar urządzeń','Device radar')}<ArrowRight/></button></div>
      <div className="scroll"><table><thead><tr>{[t('Protokół','Protocol'),t('Karta','Adapter'),t('Brama','Gateway'),t('Metryka trasy','Route metric')].map(h=><th key={h}>{h}</th>)}</tr></thead>
        <tbody>{routes.map((r,i)=><tr key={i}><td>IPv{r.family}</td><td>{r.adapter}</td>
          <td className="mono">{r.gateway??t('Bezpośrednio','On-link')}</td><td>{r.metric}</td></tr>)}</tbody>
      </table></div>
      {!routes.length&&<p className="empty">{routes_ok?t('Brak wpisów','No entries'):t('Brak danych','Unavailable')}</p>}
    </section>
    <section className="card info">
      <div className="title"><h2><Network/>{t('Adresy lokalne','Local addresses')}</h2>
        <button className="link" onClick={()=>go('network')}>{t('Ruch sieciowy','Live traffic')}<ArrowRight/></button></div>
      {s.adapters.map(a=><div key={a.name} className="row addressRow"><b>{a.name}</b><span className="mono">{a.ips.join(' · ')||'—'}</span></div>)}
    </section>
    <p className="hint"><Stethoscope/>{t('AEGIS odczytuje konfigurację bez wysyłania pakietów testowych. Nie sprawdza działania DNS ani internetu. Metryka samej trasy nie określa, z której karty skorzysta system.','AEGIS reads local configuration without sending test packets. DNS and internet connectivity are untested. Route metrics alone do not identify the adapter the OS will use.')}</p>
  </>
}

export function Events({session,profiles,t,go,select}:Props&{session:Session;profiles:Profile[];select:(id:string)=>void}){
  const [kind,filter]=useState('all')
  const rows=session.log.filter(e=>kind==='all'||e.kind===kind)
  const names:Record<Change['kind'],string>={
    appeared:t('Nowy wpis urządzenia','New device entry'),
    returned:t('Ponowny wpis urządzenia','Device listed again'),
    gateway:t('Zmiana trasy domyślnej','Default route changed'),
    listener:t('Nowy nasłuch TCP','New TCP listener')
  }
  return <>
    <section className="card info">
      <div className="title"><h2><Bell/>{t('Zmiany w tej sesji','Changes this session')}<em>{rows.length}</em></h2>
        <select value={kind} aria-label={t('Rodzaj zdarzenia','Event type')} onChange={e=>filter(e.target.value)}>
          <option value="all">{t('Wszystkie zdarzenia','All events')}</option>
          {Object.entries(names).map(([v,n])=><option key={v} value={v}>{n}</option>)}
        </select></div>
      <p>{t('Do 100 ostatnich zmian w pamięci, do zamknięcia aplikacji. Takie same wpisy w odstępach poniżej minuty są grupowane.','Up to 100 recent changes in memory until you quit. Identical changes less than a minute apart are grouped.')}</p>
      {!rows.length&&<div className="empty">{t('Brak zmian dla wybranego filtra.','No changes for this filter.')}</div>}
      {rows.map((event,i)=>{
        const id=event.device
        const Icon=id?Radar:event.kind==='gateway'?Router:Waypoints
        const available=!id||session.devices.some(d=>d.id===id)
        const profile=id?profiles.find(p=>p.id===id):null
        const open=()=>id?select(id):event.kind==='gateway'?go('diagnostics'):go('connections','local:'+event.detail.split(' · ')[0])
        return <div key={event.at+'-'+i} className="eventRow">
          <time title={new Date(event.at).toLocaleString()}>{clock(event.at)}</time><Icon/>
          <div><b>{names[event.kind]}{event.repeats&&<span className="repeat">×{event.repeats}</span>}</b>
            <p>{profile?.name&&profile.name+' · '}{event.subject}{event.kind==='gateway'?' → ':' · '}{event.detail}</p></div>
          {available&&<button className="icon" aria-label={t('Pokaż szczegóły','Show details')} onClick={open}><ArrowRight/></button>}
        </div>
      })}
    </section>
    <p className="hint"><CircleAlert/>{t('Nowy wpis może pochodzić ze zwykłego ruchu sieciowego. Nasłuch na wszystkich adresach lokalnych nie oznacza dostępności z internetu. Zmiany między odczytami mogą umknąć.','Normal network activity can create new entries. A wildcard listener does not prove internet exposure. Changes between samples can be missed.')}</p>
  </>
}
