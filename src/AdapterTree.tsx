import { useState } from 'react'
import { ChevronRight, Laptop, Network, Router, Waypoints } from 'lucide-react'
import type { L } from './charts'
import { displayName, type Lan, type Device, type Profile } from './lan'
import { segments } from './topology'
import './topology.css'

type Props={t:L;lan:Lan;devices:Device[];profiles:Profile[];select:(id:string)=>void}
export function Topology({t,lan,devices,profiles,select}:Props){
  const [opened,toggle]=useState(false)
  const [adapter,set]=useState('')
  const [limit,more]=useState(12)
  const options=opened?segments(lan,devices):[]
  const chosen=options.find(a=>a.adapter===adapter)??options[0]
  return <section className="card topology">
    <button className="expandTree" aria-expanded={opened} onClick={()=>toggle(!opened)}>
      <Network/>{t('Topologia według kart','Topology by adapter')}<ChevronRight/></button>
    {opened&&<>
      <p>{t('Pokaż wszystkie aktualne wpisy systemu dla wybranej karty. Linie oznaczają przypisanie do interfejsu. Fizyczny układ sieci jest nieznany. Filtry radaru są niezależne.','View current OS entries for one adapter. Lines show interface membership. Physical links are unknown. Radar filters are independent.')}</p>
      {!chosen?<p>{t('Brak aktualnych danych o kartach z trasą lub sąsiadami.','No current routes or neighbors to display.')}</p>:<>
        <div className="treeHead"><Laptop/>{t('Ten komputer','This computer')}<ChevronRight/>
          <select aria-label={t('Karta w topologii','Topology adapter')} value={chosen.adapter} onChange={e=>{set(e.target.value);more(12)}}>
            {options.map(a=><option key={a.adapter}>{a.adapter}</option>)}
          </select>
        </div>
        <div className="branches">
          <div><h2><Router/>{t('Trasy domyślne','Default routes')}<em>{chosen.links.length}</em></h2>
            {!lan.routes_ok?<p>{t('Odczyt tras niedostępny.','Routes unavailable.')}</p>:!chosen.links.length?<p>{t('Brak trasy domyślnej na tej karcie.','No default route on this adapter.')}</p>:null}
            {chosen.links.map(({route:r,device:d},i)=><div className="branch" key={i}>
              <span>IPv{r.family} · {r.gateway??t('Bezpośrednia','On-link')}</span>
              <small>{t('Metryka','Metric')} {r.metric}</small>
              {d?<button onClick={()=>select(d.id)}>{displayName(d,profiles)}<ChevronRight/></button>:
                r.gateway&&<small>{t('Brak jednoznacznego wpisu sąsiada','No unique neighbor match')}</small>}
            </div>)}
          </div>
          <div><h2><Waypoints/>{t('W pamięci sąsiadów','Neighbor cache')}<em>{chosen.neighbors.length}</em></h2>
            {!lan.neighbors_ok?<p>{t('Brak aktualnego odczytu.','Current table unavailable.')}</p>:!chosen.neighbors.length?<p>{t('Brak wpisów.','No entries.')}</p>:null}
            {chosen.neighbors.slice(0,limit).map(d=><div key={d.id} className="branch">
              <button data-member onClick={()=>select(d.id)}>{displayName(d,profiles)}<ChevronRight/></button>
              <small>{d.mac} · {d.entries.map(e=>e.ip).join(' · ')}</small>
            </div>)}
            {chosen.neighbors.length>limit&&<button className="action" onClick={()=>more(limit+12)}>{t('Pokaż kolejne','Show more')}</button>}
          </div>
        </div>
      </>}
    </>}
  </section>
}
