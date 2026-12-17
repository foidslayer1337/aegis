import { useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { Archive, ArrowRight, Download, History, RotateCw, ShieldCheck } from 'lucide-react'
import type { L } from './charts'
import { daySpan, today, type Maybe } from './model'
import { kinds } from './alerts'
import { names } from './Notices'
import { filterArchive, type ArchiveResult } from './archiveModel'
import { periods } from './periods'
import type { Go } from './views'
import './event-archive.css'

type Range = {from:number;until:number}
const pageSize = 40
const timeLabel = new Intl.DateTimeFormat(undefined,{hour:'2-digit',minute:'2-digit',hour12:false,timeZoneName:'shortOffset'})

export function EventArchive({t,days,revision,failed,go,notify,range,initialDate}: {
  t:L;days:Maybe;revision:number;failed:boolean;go:Go;notify:(msg:string)=>void;range?:Range;initialDate?:string
}) {
  const inline=!!range
  const [date,setDate]=useState(()=>initialDate??today())
  const {from,until}=range??daySpan(date)
  const [data,setData]=useState<{from:number;until:number;archive:ArchiveResult}>()
  const [error,setError]=useState('')
  const [refresh,reload]=useState(0)
  const [pending,setPending]=useState<boolean|null>(null)
  const [working,setWorking]=useState(false)
  const [kind,pick]=useState('all')
  const [review,toggle]=useState(false)
  const [page,show]=useState(0)
  const active=!!days&&Number.isFinite(from)&&Number.isFinite(until)&&until>from

  useEffect(()=>{
    let stopped=false
    setError('')
    if(!active)return
    const read=async()=>{
      try{
        const archive=await invoke<ArchiveResult>('read_event_archive',{from,until})
        if(!stopped){setData({from,until,archive});setError('')}
      }catch(e){
        if(!stopped){setData(undefined);setError(String(e))}
      }
    }
    void read()
    const timer=window.setInterval(read,60_000)
    return ()=>{stopped=true;window.clearInterval(timer)}
  },[active,from,until,days,revision,refresh])

  const archive=active&&data?.from===from&&data.until===until?data.archive:undefined
  const labels=names(t)
  const rows=filterArchive(archive?.entries??[],kind,review)
  const pages=Math.max(1,Math.ceil(rows.length/pageSize))
  const index=Math.min(page,pages-1)

  async function change(){
    if(pending===null||working)return
    setWorking(true)
    try{
      await invoke('set_event_archive',{enabled:pending})
      setData({from,until,archive:{enabled:pending,entries:[]}})
      setPending(null)
      setError('')
      reload(n=>n+1)
    }catch(e){setError(String(e))}
    finally{setWorking(false)}
  }

  async function save(){
    if(working||!archive?.entries.length)return
    setWorking(true)
    try{
      const path=await invoke<string>('export_event_archive',{from,until})
      notify(t('Zapisano plik ','Saved file ')+path)
    }catch(e){setError(String(e))}
    finally{setWorking(false)}
  }

  function openSamples(minute:number){
    const instant = new Date(minute)
    const day = new Date(+instant-instant.getTimezoneOffset()*60_000).toISOString().slice(0,10)
    const slot = periods(day,1).find(p=>minute>=p.start&&minute<p.end)
    go('history',slot?String(slot.start)+'h':String(minute)+'d')
  }

  return <section className="card info eventArchive" data-event-archive>
    <div className="title">
      <h2><Archive/>{t('Archiwum zdarzeń','Event archive')}</h2>
      {inline
        ? <button className="link" data-open-archive onClick={()=>go('events','archive:'+date)}><ArrowRight/>{t('Otwórz archiwum','Open archive')}</button>
        : <button className="link" data-session-events onClick={()=>go('events')}><ArrowRight/>{t('Bieżąca sesja','Current session')}</button>}
    </div>
    {!active?<div className="empty">
      <p>{t('Włącz historię lokalną, aby korzystać z archiwum zdarzeń.','Enable local history to use the event archive.')}</p>
      {!inline&&<button className="action" onClick={()=>go('settings')}>{t('Ustawienia','Settings')}</button>}
    </div>:<>
      {!inline&&<p>{t('Zapis lokalny liczy zaobserwowane zmiany według minuty i kategorii. Szczegóły z bieżącej sesji nie są zapisywane. Archiwum wygasa zgodnie z okresem historii.','Local storage counts observed changes by minute and category. Current session details are excluded. Entries expire with the history retention period.')}</p>}
      {failed&&<p role="status">{t('Ostatni zapis archiwum się nie powiódł. W archiwum może brakować wpisów.','The last archive write failed. The archive may have gaps.')}</p>}
      {error&&<p role="alert">{error} <button className="link" onClick={()=>reload(v=>v+1)}><RotateCw/>{t('Ponów odczyt','Reload archive')}</button></p>}
      {!archive&&!error&&<p role="status">{t('Odczyt archiwum…','Reading archive…')}</p>}
      {archive&&!inline&&<div className="controls archiveTools">
        <input type="date" aria-label={t('Data archiwum','Archive date')} max={today()} value={date}
          disabled={working} onChange={e=>{setDate(e.target.value||today());show(0)}}/>
        <button className="action" data-archive-toggle disabled={working}
          onClick={()=>setPending(!archive.enabled)}><ShieldCheck/>
          {archive.enabled?t('Wyłącz i usuń archiwum','Turn off and delete archive'):t('Włącz archiwum','Enable archive')}</button>
        <button className="action" data-archive-export disabled={working||!archive.entries.length} onClick={save} title={t('Eksportuj wszystkie kategorie dnia','Export all categories for the day')}><Download/>{t('CSV dnia','Day CSV')}</button>
      </div>}
      {pending!==null&&<div className="confirm">
        <p>{pending?t('Zapisywać liczbę zdarzeń od teraz? Nie zostaną zapisane adresy IP, nazwy procesów ani identyfikatory urządzeń.','Start storing counts from now on? IP addresses, process names and device identifiers are excluded.'):
          t('Usunąć archiwum zdarzeń? Pomiary i opcjonalne szczegóły pozostaną w historii.','Delete the event archive? Samples and optional details will remain in history.')}</p>
        <button className="action" data-archive-confirm disabled={working} onClick={change}>{t('Potwierdź','Confirm')}</button>
        <button className="action" disabled={working} onClick={()=>setPending(null)}>{t('Anuluj','Cancel')}</button>
      </div>}
      {archive&&!archive.enabled&&<p>{t('Archiwum jest wyłączone.','The archive is off.')}</p>}
      {archive?.enabled&&<>
        {!inline&&<div className="controls archiveTools">
          <select aria-label={t('Kategoria archiwum','Archive category')} value={kind} onChange={e=>{pick(e.target.value);show(0)}}>
            <option value="all">{t('Wszystkie zdarzenia','All events')}</option>
            {kinds.map(k=><option key={k} value={k}>{labels[k]}</option>)}
          </select>
          <label className="trust"><input type="checkbox" checked={review} onChange={e=>{toggle(e.target.checked);show(0)}}/>{t('Do sprawdzenia','Review only')}</label>
          <span className="mono">{rows.reduce((n,e)=>n+e.count,0)} {t('obserwacji','observations')}</span>
        </div>}
        {rows.length===0?<p className="empty">{t('Brak zapisanych zdarzeń dla tego zakresu.','No saved events in this range.')}</p>:
          <div className="scroll"><table>
            <thead><tr><th scope="col">{t('Minuta','Minute')}</th><th scope="col">{t('Zdarzenie','Event')}</th><th scope="col">{t('Liczba','Count')}</th></tr></thead>
            <tbody>{rows.slice(index*pageSize,(index+1)*pageSize).map(e=><tr key={e.minute+':'+e.kind}>
              <td className="mono">{inline?timeLabel.format(e.minute):
                <button className="plain" onClick={()=>openSamples(e.minute)}
                  title={t('Otwórz pomiary z tej godziny','Open samples for this hour')}><History/> {timeLabel.format(e.minute)}</button>}</td>
              <td>{labels[e.kind]}</td><td className="mono">{e.count}</td>
            </tr>)}</tbody>
          </table></div>}
        {pages>1&&<div className="pager">
          <button disabled={index===0} onClick={()=>show(index-1)} aria-label={t('Poprzednia strona','Previous page')}>←</button>
          {index+1} / {pages}
          <button disabled={index+1>=pages} onClick={()=>show(index+1)} aria-label={t('Następna strona','Next page')}>→</button>
        </div>}
      </>}
    </>}
  </section>
}
