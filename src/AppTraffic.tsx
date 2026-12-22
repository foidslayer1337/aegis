import { useState } from 'react'
import { Activity, ArrowUpRight, Search } from 'lucide-react'
import { Chart, clock, type L } from './charts'
import { bytes, speed, type AppTrafficFrame, type Tick } from './model'
import { processKey, trafficFrames, trafficPoints, trafficTotals } from './appTraffic'
import type { Go } from './views'

export function AppTraffic({series,sample,t,go}:{series:Tick[];sample?:AppTrafficFrame;t:L;go:Go}){
  const [query,setQuery]=useState('')
  const [range,setRange]=useState(900)
  const [selection,select]=useState('')
  const [page,setPage]=useState(0)
  if(!sample||sample.status==='unsupported'){
    return <section className="card info" data-app-traffic="unsupported">
      <h2><Activity/>{t('Pomiar TCP niedostępny','TCP measurement unavailable')}</h2>
      <p>{t('Ta platforma nie udostępnia jeszcze licznika AEGIS.','AEGIS does not have a counter provider for this platform yet.')}</p>
      <button className="action" onClick={()=>go('connections')}>{t('Otwórz połączenia','Open connections')} <ArrowUpRight/></button>
    </section>
  }
  const frames=trafficFrames(series,sample,range)
  const all=trafficTotals(frames)
  const needle=query.trim().toLocaleLowerCase()
  const rows=all.filter(row=>row.name.toLocaleLowerCase().includes(needle)||String(row.pid).includes(needle))
  const pages=Math.max(1,Math.ceil(rows.length/20))
  const index=Math.min(page,pages-1)
  const selected=all.find(row=>processKey(row)===selection)??rows[0]
  const latest=new Map(sample.rows.map(row=>[processKey(row),row]))
  return <>
    <section className="card table" data-app-traffic={sample.status}>
      <div className="title">
        <h2><Activity/>{t('Zaobserwowany transfer TCP','Observed TCP traffic')}</h2>
        <div className="controls"><label className="filter"><Search/><input type="search" aria-label={t('Filtruj procesy','Filter processes')}
          placeholder={t('Proces lub PID…','Process or PID…')} value={query} onChange={event=>{setQuery(event.target.value);select('');setPage(0)}}/></label>
          <select aria-label={t('Zakres transferu','Traffic range')} value={range} onChange={event=>{setRange(Number(event.target.value));setPage(0)}}>
            {[60,300,900].map(seconds=><option key={seconds} value={seconds}>{seconds/60} min</option>)}
          </select></div>
      </div>
      <p className="mono">{sample.status==='unavailable'
        ?t('Nie udało się odczytać bieżących liczników TCP','Current TCP counters unavailable')
        :sample.status==='baseline'?t('Pierwszy odczyt · czekam na kolejny','First reading · waiting for the next one')
        :t('Porównane połączenia','Comparable sockets')+' '+sample.comparable+' / '+sample.examined+' · '+clock(sample.at)}</p>
      {sample.error&&<p>{sample.error}</p>}
      <p>{t('Bez przypisania w ostatnim pomiarze','Unattributed in the latest reading')} · ↓ {bytes(sample.unassigned?.rx??null)} · ↑ {bytes(sample.unassigned?.tx??null)}</p>
      {frames.some(frame=>frame.limited)&&<p>{t('Część procesów przekroczyła limit rankingu.','Some processes exceeded the ranking limit.')}</p>}
      {rows.length>0&&<div className="scroll"><table>
        <thead><tr><th>{t('Proces','Process')}</th><th>PID</th><th>RX/s</th><th>TX/s</th><th>RX · {range/60} min</th><th>TX · {range/60} min</th></tr></thead>
        <tbody>{rows.slice(index*20,index*20+20).map(row=>{
          const key=processKey(row)
          const current=latest.get(key)
          const seconds=sample.interval_ms/1000
          return <tr key={key} data-process-traffic={key}>
            <td><button className="plain" aria-pressed={key===(selected&&processKey(selected))} onClick={()=>select(key)}>{row.name}</button></td>
            <td className="mono">{row.pid}</td><td>{speed(current&&seconds>0?current.bytes.rx/seconds:null)}</td>
            <td>{speed(current&&seconds>0?current.bytes.tx/seconds:null)}</td><td>{bytes(row.bytes.rx)}</td><td>{bytes(row.bytes.tx)}</td>
          </tr>
        })}</tbody>
      </table></div>}
      {!rows.length&&<p className="empty">{t('Brak pasujących pomiarów TCP dla procesów w wybranym zakresie.','No matching per-process TCP readings in this range.')}</p>}
      {pages>1&&<div className="pager">
        <button disabled={index===0} onClick={()=>setPage(index-1)}>←</button>{index+1} / {pages}
        <button disabled={index+1===pages} onClick={()=>setPage(index+1)}>→</button>
      </div>}
    </section>
    {selected&&<section aria-label={t('Historia procesu','Process history')}>
      <div className="controls">
        <strong>{selected.name} · PID {selected.pid}</strong>
        {latest.has(processKey(selected))&&<button className="action" onClick={()=>go('connections','pid:'+selected.pid)}>{t('Bieżące połączenia PID','Current sockets for this PID')} <ArrowUpRight/></button>}
      </div>
      <Chart points={trafficPoints(frames,processKey(selected))} t={t} range={range}/>
    </section>}
    <p className="hint">{t('Liczniki ładunku TCP obejmują porównywalne połączenia, także lokalne. Krótkie połączenia i UDP mogą być pominięte. Historia obejmuje do 15 minut w pamięci okna.',
      'TCP payload counters cover comparable sockets, including loopback. Short-lived connections and UDP can be absent. The desktop keeps up to 15 minutes in memory.')}</p>
  </>
}
