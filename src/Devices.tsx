import { Topology } from './AdapterTree'
import { DeviceHistory } from './DeviceHistory'
import { ReverseName } from './ReverseName'
import { useState } from 'react'
import { BadgeCheck, ChevronLeft, ChevronRight, CircleAlert, Database, Download, History, Laptop, Network, Radar, Router, Search, ShieldCheck, Trash2, Waypoints } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import type { L } from './charts'
import { deviceEvidence, displayName, findDevices, inventory, isListed, labelOf, neighborCoverage, type Device, type Profile, type Session, type Lan } from './lan'
import { macRegistrant, type MacRegistry } from './macPrefixes'

type Common = { t:L; profiles:Profile[] }
type HostNames = {at:number; source:string; partial:boolean; entries:Record<string,string[]>}
type Props = Common & {
  session:Session; lan:Lan; initial:string; focus:string
  save:(id:string,name:string,trusted:boolean)=>boolean; clear:()=>void
  connections:(ip:string)=>void
  sampling:'live'|'paused'|'unavailable'
  notify:(message:string)=>void
  macRegistry:MacRegistry
  importingRegistry:boolean
  importRegistry:(files:File[])=>Promise<void>
  clearRegistry:()=>void
}

const stateName=(d:Device,lan:Lan,t:L)=>({
  reachable:t('Osiągalny wg systemu','OS reports reachable'),
  static:t('Wpis stały','Static entry'),
  cached:t('W pamięci','Cached'),
  checking:t('System sprawdza','OS checking'),
  stale:t('Niepotwierdzony','Stale entry'),
  past:t('Poza tabelą','No longer listed'),
  unknown:t('Ostatni znany wpis','Previous reading')
})[deviceEvidence(d,lan)]
const time=(at:number)=>new Date(at).toLocaleTimeString('pl-PL',{hour12:false})
const primary=(d:Device)=>d.entries.find(e=>e.ip.includes('.'))?.ip??d.entries[0].ip

function DeviceIcon({device}:{device:Device}) {
  return device.gateway?<Router/>:<Network/>
}

function RadarPlot({devices,selected,pick,profiles,t,lan}:{devices:Device[];selected?:string;pick:(id:string)=>void;lan:Lan}&Common) {
  const count=devices.length
  // Slots describe cache membership only. Distances and connecting lines are illustrative.
  const positions=devices.map((_,i)=>{
    const angle=-Math.PI/2+2*Math.PI*i/Math.max(count,1)
    return {x:50+35*Math.cos(angle),y:48+35*Math.sin(angle)}
  })
  return <div className="radarPlot" role="group" aria-label={t('Radar sąsiadów','Neighbor radar')}>
    <svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
      {positions.map(({x,y},i)=>isListed(devices[i],lan)&&<line key={devices[i].id} x1={50} y1={48} x2={x} y2={y}
        className={selected===devices[i].id?'activeEdge':''} vectorEffect="non-scaling-stroke"/>)}
    </svg>
    <div className="here"><span><Laptop/></span><b>{t('Ten komputer','This computer')}</b></div>
    {devices.map((d,i)=>{
      const label=displayName(d,profiles)
      const trusted=labelOf(d,profiles)?.trusted
      return <button key={d.id} type="button" className={'deviceNode '+deviceEvidence(d,lan)}
        aria-pressed={selected===d.id} onClick={()=>pick(d.id)}
        aria-label={label+' · '+d.adapter+' · '+stateName(d,lan,t)}
        title={label+' · '+d.mac+' · '+stateName(d,lan,t)}
        style={{left:positions[i].x+'%',top:positions[i].y+'%'}}>
        <span><DeviceIcon device={d}/>{trusted&&<BadgeCheck className="checkDot"/>}</span>
        <b>{label}</b>
      </button>
    })}
  </div>
}

function Details({d,profiles,t,save,connections,lan,macRegistry,openHistory}:{
  d:Device; openHistory:(device:Device)=>void
}&Pick<Props,'profiles'|'t'|'save'|'connections'|'lan'|'macRegistry'>) {
  const profile=labelOf(d,profiles)
  const [name,setName]=useState(profile?.name??'')
  const [trusted,setTrusted]=useState(profile?.trusted??false)
  const [hostRead,setHostRead]=useState<{key:string; answer:HostNames}>()
  const [hostError,setHostError]=useState('')
  const [readingHosts,setReadingHosts]=useState(false)
  const dirty=(profile?.name??'')!==name.trim()||(profile?.trusted??false)!==trusted
  const flag=Number.parseInt(d.mac.slice(0,2),16)&2
  const registrant=macRegistrant(d.mac,macRegistry)
  const addresses=[...new Set(d.entries.map(e=>e.ip))].sort()
  const hostKey=addresses.join('/')
  const hostNames=hostRead?.key===hostKey?hostRead.answer:undefined
  const nameRows=hostNames?Object.entries(hostNames.entries).filter(([,names])=>names.length):[]
  const readNames=async()=>{
    setReadingHosts(true)
    setHostError('')
    setHostRead(undefined)
    try {
      const answer=await invoke<HostNames>('read_host_names',{addresses})
      setHostRead({key:hostKey,answer})
    }catch(error){setHostError(t('Błąd odczytu pliku hosts','Could not read the hosts file')+' · '+String(error))}
    finally{setReadingHosts(false)}
  }
  return <section className="card deviceDetails">
    <div className="detailHeading">
      <div className="deviceGlyph"><DeviceIcon device={d}/></div>
      <div><h2>{profile?.name||(d.gateway?t('Brama domyślna','Default gateway'):primary(d))}</h2>
        <p>{stateName(d,lan,t)}</p></div>
      {profile?.trusted&&<ShieldCheck className="ok"/>}
    </div>
    <dl>
      <dt>MAC</dt><dd className="mono">{d.mac}</dd>
      {macRegistry.size>0&&<>
        <dt>{t('Rejestrant bloku MAC','MAC block registrant')}</dt>
        <dd data-mac-registrant>{registrant?<>{registrant.name} <small className="mono">{registrant.prefix}/{registrant.bits}</small></>:
          flag?t('Adres lokalnie nadany','Locally assigned address'):t('Brak dopasowania','No match')}</dd>
      </>}
      <dt>{t('Interfejs','Interface')}</dt><dd>{d.adapter}</dd>
      <dt>{t('Pierwszy wpis','First listed')}</dt><dd>{new Date(d.first).toLocaleString(t('pl-PL','en-GB'))}</dd>
      <dt>{t('Ostatni wpis','Last listed')}</dt><dd>{new Date(d.last).toLocaleString(t('pl-PL','en-GB'))}</dd>
      {d.entries.map(e=><div key={e.ip} className="detailIP"><dt>{e.ip.includes(':')?'IPv6':'IPv4'}</dt>
        <dd><button className="plain mono" title={t('Filtruj połączenia','Filter connections')} onClick={()=>connections(e.ip)}>{e.ip}</button></dd></div>)}
    </dl>
    <div className="hostsEvidence">
      <div className="controls">
        <button className="action" disabled={readingHosts} type="button" onClick={()=>void readNames()}>
          <Search/>{t('Sprawdź plik hosts','Check hosts file')}
        </button>
        <button className="action" type="button" onClick={()=>openHistory(d)}>
          <History/>{t('Pokaż w archiwum','View in archive')}
        </button>
      </div>
      {hostError&&<p role="alert">{hostError}</p>}
      {hostNames&&<div data-host-names>
        <p className="mono">{hostNames.source+' · '+time(hostNames.at)}</p>
        {nameRows.length?<ul>{nameRows.map(([address,names])=><li key={address}>
          <span className="mono">{address}</span>{' · '+names.join(', ')}
        </li>)}</ul>:<p>{t('Brak nazw dla tych adresów w pliku hosts.','No names for these addresses in the hosts file.')}</p>}
        {hostNames.partial&&<p>{t('Limit ośmiu nazw na adres.','Limited to eight names per address.')}</p>}
      </div>}
    </div>
    <ReverseName adapter={d.adapter} addresses={addresses} current={isListed(d,lan)} t={t}/>
    <form onSubmit={e=>{e.preventDefault();if(dirty&&save(d.id,name,trusted))setName(name.trim())}}>
      <label>{t('Własna nazwa','Device label')}
        <input value={name} maxLength={48} onChange={e=>setName(e.target.value)}
          placeholder={t('Nadaj nazwę…','Add a label…')}/></label>
      <label className="trust"><input type="checkbox" checked={trusted} onChange={e=>setTrusted(e.target.checked)}/>
        {t('Oznacz jako zaufane','Mark as trusted')}</label>
      <div className="controls">
        <button className="action primary" disabled={!dirty} type="submit">{t('Zapisz lokalnie','Save locally')}</button>
        {profile&&<button type="button" className="action" onClick={()=>{if(save(d.id,'',false)){setName('');setTrusted(false)}}}>{t('Zapomnij','Forget')}</button>}
      </div>
    </form>
    <p>{flag?t('Lokalnie nadany MAC może się zmieniać. ','Locally assigned MACs can change. '):''}
      {t('Zapis obejmuje kartę, MAC i etykietę. Zaufanie to Twój opis, bez wpływu na zaporę.','Saves adapter, MAC and label. Trust is your annotation and has no firewall effect.')}</p>
  </section>
}

export function Devices({session,lan,t,profiles,save,initial,focus,connections,clear,sampling,notify,
  macRegistry,importingRegistry,importRegistry,clearRegistry}:Props){
  const [query,setQuery]=useState(initial)
  const [kind,setKind]=useState(focus?'session':'current')
  const [adapter,setAdapter]=useState('')
  const [id,pick]=useState(focus)
  const [index,setIndex]=useState(0)
  const [confirm,setConfirm]=useState(false)
  const [exporting,setExporting]=useState(false)
  const [historyTarget,setHistoryTarget]=useState<{adapter:string;mac:string;revision:number}>()
  const adapters=[...new Set(session.devices.map(d=>d.adapter))]
  const list=findDevices(session.devices,profiles,query).filter(d=>
    (!adapter||d.adapter===adapter)&&(kind==='current'?(lan.neighbors_ok?isListed(d,lan):d.present):kind==='trusted'?labelOf(d,profiles)?.trusted:
      kind==='unmarked'?!labelOf(d,profiles)?.trusted:kind==='past'?deviceEvidence(d,lan)==='past':
      kind==='reachable'?deviceEvidence(d,lan)==='reachable':
      kind==='cached'?['cached','stale','checking','static'].includes(deviceEvidence(d,lan)):true))
  const pages=Math.ceil(list.length/8)
  const selectedIndex=list.findIndex(d=>d.id===id)
  const page=selectedIndex<0?Math.max(0,Math.min(index,pages-1)):Math.floor(selectedIndex/8)
  const visible=list.slice(page*8,page*8+8)
  const selected=visible.find(d=>d.id===id)??visible[0]
  const reset=()=>{pick('');setIndex(0)}
  const turn=(n:number)=>{setIndex(n);pick('')}
  const openHistory=(device:Device)=>{
    setHistoryTarget(old=>({adapter:device.adapter,mac:device.mac,revision:(old?.revision??0)+1}))
    requestAnimationFrame(()=>document.querySelector('#device-history')?.scrollIntoView({block:'start'}))
  }
  const coverage=neighborCoverage(lan)
  const coverageLabel={
    complete:t('Pełna tabela','Complete table'),
    partial:t('Częściowa tabela','Partial table'),
    unavailable:t('Brak odczytu','Read unavailable')
  }[coverage]
  const exportInventory=async()=>{
    setExporting(true)
    try {
      const path=await invoke<string>('export_inventory',{view:inventory(lan,list,profiles,sampling)})
      notify(t('Zapisano plik ','Saved file ')+path)
    }catch(error){notify(t('Eksport nieudany. ','Export failed. ')+String(error))}
    finally{setExporting(false)}
  }
  return <>
    <div className="lanToolbar">
      <label className="filter"><Search/><input type="search" value={query} onChange={e=>{setQuery(e.target.value);reset()}} placeholder={t('Nazwa, IP lub MAC','Name, IP or MAC')}/></label>
      <select aria-label={t('Stan urządzeń','Device status')} value={kind} onChange={e=>{setKind(e.target.value);reset()}}>
        <option value="current">{t('W tabeli','In table')}</option><option value="session">{t('Cała sesja','All session')}</option>
        <option value="reachable">{t('Osiągalne wg systemu','OS reports reachable')}</option>
        <option value="cached">{t('Pozostałe wpisy z cache','Other cache entries')}</option>
        <option value="trusted">{t('Zaufane','Trusted')}</option><option value="unmarked">{t('Bez zaufania','Unmarked')}</option>
        <option value="past">{t('Poza tabelą','No longer listed')}</option>
      </select>
      <button className="action" data-export-inventory disabled={!list.length||exporting}
        title={t('Eksport obejmuje wszystkie wyniki filtrów, adresy i lokalne oznaczenia.','Export includes all filtered results, addresses and local labels.')}
        onClick={()=>void exportInventory()}><Download/>{t('Eksport JSON','Export JSON')}</button>
      <select value={adapter} aria-label={t('Karta sieciowa','Adapter')} onChange={e=>{setAdapter(e.target.value);reset()}}>
        <option value="">{t('Wszystkie karty','All adapters')}</option>{adapters.map(a=><option key={a}>{a}</option>)}
      </select>
      <span className="mono radarSource"><b data-coverage={coverage}>{coverageLabel}</b>
        {' · '+lan.source+' · '+time(lan.at)}</span>
    </div>
    {!!(lan.errors.length||lan.limited||lan.neighbors_partial)&&<div className="warning"><CircleAlert/><div>
      {!lan.neighbors_ok?t('Odczyt nieudany. Pokazano ostatnią znaną tabelę.','Read failed. Showing the last known table.'):
        coverage==='partial'?t('Poprzednie wpisy znajdziesz w widoku „Cała sesja”.','Find earlier entries under “All session”.'):
        t('Brak pełnego odczytu tras.','Routes are incomplete.')}
      {lan.neighbors_partial?' '+t('Źródło obejmuje tylko IPv4.','The source covers IPv4 only.'):''}
      {lan.limited?' '+t('Limit 1024 wpisów.','1,024 entry limit.'):''} {lan.errors.join(' · ')}</div></div>}
    <Topology t={t} lan={lan} devices={session.devices} profiles={profiles} select={id=>{
      setQuery('');setKind('current');setAdapter('');setIndex(0);pick(id)
      requestAnimationFrame(()=>document.querySelector('.deviceDetails')?.scrollIntoView({block:'center'}))
    }}/>
    <div className="lanColumns"><section className="card plotCard">
      <div className="title"><h2><Radar/>{t('Radar urządzeń','Device radar')}<em>{list.length}</em></h2>
        {pages>1&&<div className="pager">
          <button disabled={!page} aria-label={t('Poprzednie','Previous')} onClick={()=>turn(page-1)}><ChevronLeft/></button>
          {page+1}/{pages}
          <button disabled={page+1>=pages} aria-label={t('Następne','Next')} onClick={()=>turn(page+1)}><ChevronRight/></button></div>}</div>
      <RadarPlot devices={visible} selected={selected?.id} pick={pick} profiles={profiles} t={t} lan={lan}/>
      <div className="legend"><span><i/>{t('Osiągalny wg systemu','OS reports reachable')}</span><span><i/>{t('Pozostałe wpisy','Other entries')}</span>
        <span><i/>{t('Poprzednie wpisy','Earlier entries')}</span><span><Router/>{t('Brama','Gateway')}</span>
        <span><BadgeCheck/>{t('Zaufane','Trusted')}</span></div>
      <p>{t('Położenie jest umowne. Przerywane linie oznaczają wpisy w pamięci systemu. Kształt sieci i odległości pozostają nieznane.','Schematic layout. Dashed lines represent OS cache entries. Physical links and distances are unknown.')}</p>
    </section>
    {selected?<Details key={selected.id+JSON.stringify(labelOf(selected,profiles))} d={selected} t={t} save={save}
      connections={connections} profiles={profiles} lan={lan} macRegistry={macRegistry} openHistory={openHistory}/>:<section className="card info">
      <h2><Waypoints/>{t('Brak pasujących wpisów','No matching entries')}</h2>
      <p>{t('System poznaje sąsiadów podczas zwykłego korzystania z sieci. Pusta tabela nie wyklucza obecności innych urządzeń.','Your OS learns neighbors during normal network use. An empty table does not rule out other devices.')}</p>
      {(query||kind!=='current'||adapter)&&<button className="action" onClick={()=>{setKind('current');setAdapter('');setQuery('');reset()}}>{t('Wyczyść filtry','Clear filters')}</button>}
    </section>}</div>
    {visible.length>0&&<section className="card table"><div className="title"><h2><Network/>{t('Urządzenia na tej stronie','Devices on this page')}</h2></div>
      <div className="scroll"><table><thead><tr>{[t('Nazwa lub IP','Name or IP'),'MAC',t('Karta','Adapter'),t('Stan wpisu','Entry state'),t('Ostatni wpis','Last listed')].map(h=><th key={h}>{h}</th>)}</tr></thead>
      <tbody>{visible.map(d=><tr key={d.id} className={selected?.id===d.id?'picked':''}>
        <td><button className="plain" onClick={()=>pick(d.id)}>{displayName(d,profiles)} {labelOf(d,profiles)?.trusted&&<BadgeCheck className="ok"/>}</button></td>
        <td className="mono">{d.mac}</td><td>{d.adapter}</td><td>{stateName(d,lan,t)}</td><td>{time(d.last)}</td>
      </tr>)}</tbody></table></div></section>}
    <DeviceHistory key={historyTarget?.revision??0} target={historyTarget} t={t} profiles={profiles} notify={notify}/>
    <section className="card info">
      <div className="title"><h2><Database/>{t('Rejestr MAC','MAC registry')}{macRegistry.size>0&&<em>{macRegistry.size}</em>}</h2>
        {macRegistry.size>0&&<button className="action" disabled={importingRegistry} onClick={clearRegistry}>{t('Usuń rejestr','Clear registry')}</button>}
      </div>
      <p>{t('Wczytaj rejestry IEEE MA-L, MA-M lub MA-S z CSV. Dopasowanie działa w tej sesji i wskazuje rejestranta bloku.',
        'Load IEEE MA-L, MA-M or MA-S CSV files. Matches are available for this session and identify the block registrant.')}</p>
      <label className="backupFile">{t('Wczytaj rejestr CSV','Load CSV registry')}
        <input data-mac-registry disabled={importingRegistry} type="file" multiple accept=".csv,text/csv" onChange={e=>{
          void importRegistry(Array.from(e.currentTarget.files??[]))
          e.currentTarget.value=''
        }}/>
      </label>
    </section>
    <section className="card info">
      <div className="title"><h2><History/>{t('Pamięć urządzeń','Device memory')}<em>{profiles.length}</em></h2>
        {profiles.length>0&&<button className="action" onClick={()=>setConfirm(true)}><Trash2/>{t('Wyczyść oznaczenia','Clear labels')}</button>}</div>
      <p>{t('Radar odczytuje tabelę sąsiadów co około 15 s. Wpisy usunięte z tabeli zostają w sesji do 8 godzin. Oznaczenia zapisują się niezależnie od archiwum.',
        'The Radar reads the neighbor table roughly every 15 s. Removed entries stay in the session for up to eight hours. Labels are saved independently of the archive.')}</p>
      {confirm&&<div className="confirm"><p>{t('Usunąć wszystkie zapisane nazwy i oznaczenia zaufania?','Remove all saved names and trust labels?')}</p>
        <button className="action" onClick={()=>{clear();setConfirm(false)}}>{t('Usuń','Remove')}</button> <button className="action" onClick={()=>setConfirm(false)}>{t('Anuluj','Cancel')}</button></div>}
      {profiles.filter(p=>!session.devices.some(d=>d.id===p.id)).map(p=><div className="row savedLabel" key={p.id}><span>{p.name||'—'} · {JSON.parse(p.id).join(' · ')}</span><button className="link" onClick={()=>save(p.id,'',false)}>{t('Zapomnij','Forget')}</button></div>)}
    </section>
  </>
}
