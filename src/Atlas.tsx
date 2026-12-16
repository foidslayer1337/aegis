import { useState, useMemo, useEffect, memo } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { ArrowUpRight, ChevronLeft, ChevronRight, Earth, Search, RotateCw, MapPin } from 'lucide-react'
import { activePeers, areas, isRegion, type Peer, type Index } from './places'
import { land, anchors } from './coast'
import type { Snapshot } from './model'
import type { L } from './charts'
import type { Go } from './views'
import './atlas.css'

const Land=memo(function Land(){
  return <>
    <defs><pattern id="grid" width="75" height="75" patternUnits="userSpaceOnUse"><path d="M75 0H0V75" fill="none" stroke="#90c6bb" strokeOpacity=".15"/></pattern></defs>
    <rect width="900" height="450" fill="url(#grid)"/>
    <path d={land} stroke="#527070" strokeWidth=".52" fill="#203333" fillRule="evenodd"/>
    <path d="M0 225H900M450 0V450" fill="none" stroke="#c6ffe0" strokeOpacity=".22" strokeDasharray="3 7"/>
  </>
})
function regionName(t:L){
  const special:Index={
    private:t('Prywatne i współdzielone','Private and shared'),
    loopback:t('Ten komputer','This computer'),
    special:t('Specjalne','Special use'),unknown:t('Bez przypisania','Unassigned')
  }
  let names:Intl.DisplayNames|undefined
  try{names=new Intl.DisplayNames([t('pl','en')],{type:'region'})}catch{/* use ISO codes */}
  return (key:string)=>special[key]??(isRegion(key)?names?.of(key)??key:key)
}
const size=10
type Props={t:L;peers:Peer[];go?:Go;partial:boolean}
export function Atlas({t,peers,go,partial}:Props){
  const [picked,choose]=useState('')
  const [query,find]=useState('')
  const [family,filter]=useState('')
  const [step,turn]=useState(0)
  const [nonce,retry]=useState(0)
  const [result,setResult]=useState<{key:string;index:Index;error?:string}>()
  const endpoints=Array.from(new Set(peers.map(p=>p.remote))).sort()
  const key=JSON.stringify(endpoints.slice(0,4096))
  const language=t('pl','en')
  const name=useMemo(()=>regionName(t),[language])
  useEffect(()=>{
    let active=true
    const remotes=JSON.parse(key) as string[]
    if(!remotes.length){setResult({key,index:{}});return}
    void invoke<Index>('locate',{remotes})
      .then(index=>{if(active)setResult({key,index})})
      .catch(e=>{if(active)setResult({key,index:{},error:String(e)})})
    return ()=>{active=false}
  },[key,nonce])
  const ready=result?.key===key
  const {rows,groups,all,matched,mapped}=areas(peers,result?.key===key ? result.index : {},query,picked,family,name)
  const last=Math.max(0,Math.ceil(rows.length/size)-1)
  const page=Math.min(step,last)
  const pick=(id:string)=>{choose(id===picked?'':id);turn(0)}
  const center=anchors[picked]
  const box=center?[Math.max(0,Math.min(540,center[0]-180)),Math.max(0,Math.min(270,center[1]-90)),360,180].join(' '):'0 0 900 450'
  const missing=groups.some(([id])=>isRegion(id)&&!anchors[id])
  return <section className="card atlas">
    <div className="title">
      <h2><Earth/>{go?t('Mapa połączeń','Connection map'):t('Mapa tej próbki','Sample map')}<em>TCP · {all}</em></h2>
      <div className="controls">
        <label className="filter"><Search/><input type="search" value={query} aria-label={t('Szukaj na mapie','Search map')} placeholder={t('Proces, IP, kraj…','Process, IP, country…')} onChange={e=>{find(e.target.value);turn(0)}}/></label>
        <select value={family} aria-label={t('Rodzina adresów','IP family')} onChange={e=>{filter(e.target.value);turn(0)}}>
          <option value="">IPv4 + IPv6</option><option value="4">IPv4</option><option value="6">IPv6</option>
        </select>
      </div>
    </div>
    {result?.error&&<div className="warning" role="alert">{result.error}<button className="action" onClick={()=>retry(nonce+1)}><RotateCw/>{t('Ponów','Retry')}</button></div>}
    {(partial||endpoints.length>4096)&&<p>{t('Częściowy odczyt. Mapa sprawdza do 4096 różnych punktów końcowych.','Partial reading. Up to 4,096 distinct endpoints are checked.')}</p>}
    <div className="atlasBody">
      <div className="chartSurface">
        <svg className="world" viewBox={box} aria-hidden="true">
          <Land/>
          {groups.slice().reverse().map(([id,count])=>{
            if(!anchors[id])return null
            const [x,y]=anchors[id],r=3+Math.min(7,Math.sqrt(count))
            return <g key={id} transform={'translate('+x+' '+y+') scale('+(center?.length?0.55:1)+')'} opacity={picked&&picked!==id ? .42 : 1} onClick={()=>pick(id)}>
              <title>{name(id)+' · '+count}</title>
              <circle r={r+6} opacity=".2"/><circle r={r} stroke="#0f2924" strokeWidth="1.5"/><circle r="1.6" fill="white"/>
            </g>
          })}
        </svg>
        <div className="geoSummary"><span>{ready?t('Z krajem','Country known')+' '+mapped+' / '+all:t('Sprawdzanie…','Looking up…')}</span>
          {picked&&<button onClick={()=>pick('')}>{name(picked)} ×</button>}</div>
      </div>
      <div className="areas">
        <button aria-pressed={!picked} onClick={()=>pick('')}><MapPin/>{t('Wszystkie','All')}<strong>{all}</strong></button>
        {groups.map(([id,n])=><button key={id} aria-pressed={picked===id} onClick={()=>pick(id)}>
          <span>{isRegion(id)?id:'–'}</span><b>{name(id)}</b><strong>{n}</strong>
          <i style={{width:100*n/all+'%'}}/>
        </button>)}
      </div>
    </div>
    <p>{t('Aktywne TCP według kraju adresu IP. Kropki oznaczają kraje, ich rozmiar zależy od liczby połączeń. VPN i CDN mogą zniekształcać wynik. Lokalizacja serwera, kierunek i transfer są nieznane.','Established TCP by IP country. Marker size reflects connection count. VPNs and CDNs can affect results. Server location, direction and byte counts are unknown.')}</p>
    {missing&&<p>{t('Część krajów występuje tylko na liście w tej skali.','At this scale some regions only appear in the list.')}</p>}
    <small>IP Geolocation by DB-IP · db-ip.com · 2026-12 · CC BY 4.0 · {t('indeks lokalny','local index')} · Natural Earth</small>
    <div className="atlasRows">
      <h2>{t('Połączenia TCP','TCP connections')}<em>{matched}</em></h2>
      {!rows.length?<p>{t('Brak pasujących aktywnych połączeń TCP.','No matching established TCP connections.')}</p>:
        <table><thead><tr><th>{t('Proces','Process')}</th><th>{t('Adres zdalny','Remote endpoint')}</th><th>{t('Kraj lub zakres','Region or scope')}</th><th>TCP</th></tr></thead>
          <tbody>{rows.slice(page*size,(page+1)*size).map(r=><tr key={r.pid+'|'+r.remote}>
            <td>{r.process??'—'}{r.pid!==null&&<small> PID {r.pid}</small>}</td>
            <td>{go?<button onClick={()=>go('connections',r.remote)}>{r.remote} <ArrowUpRight/></button>:r.remote}</td>
            <td>{name(r.code)}</td><td>{r.connections}</td>
          </tr>)}</tbody></table>}
      {last>0&&<div className="pager">
        <button disabled={!page} aria-label={t('Wstecz','Previous')} onClick={()=>turn(page-1)}><ChevronLeft/></button>
        {page+1} / {last+1}
        <button disabled={page===last} aria-label={t('Dalej','Next')} onClick={()=>turn(page+1)}><ChevronRight/></button>
      </div>}
    </div>
  </section>
}

export function LiveMap({s,t,go}:{s:Snapshot;t:L;go:Go}){
  const peers=useMemo(()=>activePeers(s.sockets,s.processes),[s])
  return <Atlas t={t} peers={peers} go={go} partial={s.errors.some(x=>/^tcp/i.test(x))}/>
}
