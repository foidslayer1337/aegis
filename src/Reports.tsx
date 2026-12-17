import { useEffect, useMemo, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { Activity, ArrowDownLeft, ArrowUpRight, CircleAlert, Download, FileChartColumn, History, Settings2, Timer } from 'lucide-react'
import { bytes, percent, speed, today, type Maybe } from './model'
import { labelSlot, localDate, periods, precedingPeriods, summarizeRows, type Bucket } from './periods'
import { ReportComparison } from './ReportComparison'
import type { Go } from './views'
import type { L } from './charts'

type Props={t:L;days:Maybe;at:number;go:Go;notify:(value:string)=>void}
const duration=(ms:number)=>ms<60000?Math.floor(ms/1000)+' s':ms<3600000?Math.floor(ms/60000)+' min':Math.floor(ms/3600000)+' h '+Math.floor(ms/60000)%60+' min'

export function Reports({t,days,at,go,notify}:Props){
  const [date,setDate]=useState(today)
  const [span,setSpan]=useState(1)
  const [format,setFormat]=useState('pdf')
  const [busy,setBusy]=useState(false)
  const [pending,setPending]=useState(true)
  const [error,setError]=useState('')
  const [rows,setRows]=useState<Bucket[]>([])
  const [compare,setCompare]=useState(false)
  const [baseline,setBaseline]=useState<Bucket[]>([])
  const [selection,pick]=useState<number|null>(null)
  const hourly=span===1
  const slots=useMemo(()=>periods(date,span),[date,span])
  const previous=useMemo(()=>compare?precedingPeriods(slots,span):[],[compare,slots,span])
  const minute=Math.floor(at/60000)
  useEffect(()=>{
    let cancelled=false
    setError('')
    if(!days||!slots.length){setRows([]);setBaseline([]);setPending(false);return}
    setPending(true)
    const source=previous.length?invoke<{current:Bucket[];previous:Bucket[]}>('compare_reports',{current:slots,previous}):
      invoke<Bucket[]>('report',{slots}).then(current=>({current,previous:[]}))
    void source.then(data=>{
      if(!cancelled){setRows(data.current);setBaseline(data.previous)}
    }).catch(e=>{if(!cancelled){setError(String(e));setRows([]);setBaseline([])}})
      .finally(()=>{if(!cancelled)setPending(false)})
    return ()=>{cancelled=true}
  },[slots,previous,days,minute])
  const save=async()=>{
    if(busy||pending||!days)return
    setBusy(true)
    try{
      const path=await invoke<string>('export_report',{slots,format})
      notify(t('Zapisano plik ','Saved file ')+path)
    }catch(e){notify(String(e))}finally{setBusy(false)}
  }
  const saveComparison=async()=>{
    if(busy||pending||!days||!previous.length)return
    setBusy(true)
    try{
      const path=await invoke<string>('export_comparison',{current:slots,previous})
      notify(t('Zapisano plik ','Saved file ')+path)
    }catch(e){notify(String(e))}finally{setBusy(false)}
  }
  if(days===0||days===null)return <section className="card info reportEmpty">
    <FileChartColumn/><h2>{days===0?t('Włącz historię, aby tworzyć raporty','Enable history to generate reports'):t('Brak dostępu do bazy','Storage unavailable')}</h2>
    <p>{t('Raporty korzystają z lokalnych próbek i przyrostów liczników. Wybierz 1, 7 lub 30 dni historii. Dane sprzed włączenia historii pozostaną puste.','Reports use local samples and observed counter changes. Select 1, 7 or 30 days of history. Periods before collection remain empty.')}</p>
    <button className="action" onClick={()=>go('settings')}><Settings2/>{t('Ustawienia','Settings')}</button></section>
  const summary=summarizeRows(rows)
  const selected=rows.find(b=>b.slot.start===selection)??[...rows].reverse().find(b=>b.count)??rows[0]
  const max=Math.max(1,...rows.flatMap(r=>[r.rx??0,r.tx??0]))
  const scale=(value:number|null)=>value===null||value===0?'0':Math.max(1,100*value/max)+'%'
  const heading=(row:Bucket)=>labelSlot(row.slot,hourly,true)
  const open=(row:Bucket)=>go('history',String(row.slot.start)+(hourly?'h':'d'))
  return <>
    <div className="reportTools">
      <div className="seg">{[1,7,30].map(n=><button key={n} className={span===n?'chosen':''}
        aria-pressed={span===n} onClick={()=>{setSpan(n);pick(null);setRows([]);setBaseline([]);setPending(true)}} disabled={span===n}>
        {n===1?t('Dzień','Day'):n+t(' dni',' days')}</button>)}</div>
      <label>{t('Do','Through')} <input type="date" aria-label={t('Data końcowa','End date')} value={date} min="1970-02-01" max={today()}
        onChange={e=>{if(e.target.value!==date){setDate(e.target.value);pick(null);setRows([]);setBaseline([]);setPending(true)}}}/></label>
      <button className="action reportCompareToggle" data-compare-toggle aria-pressed={compare}
        onClick={()=>{setCompare(!compare);setBaseline([]);setPending(true)}}>{t('Porównaj z poprzednim','Compare with preceding')}</button>
      <div className="controls"><select aria-label={t('Format raportu','Report format')} value={format} onChange={e=>setFormat(e.target.value)}>
        {['pdf','json','csv'].map(fmt=><option key={fmt} value={fmt}>{fmt.toUpperCase()}</option>)}</select>
        <button data-report-download className="action primary" disabled={!summary.samples||pending||busy} onClick={save}><Download/>{t('Eksportuj','Export')}</button></div>
    </div>
    {compare&&<ReportComparison current={slots} previous={previous} rows={rows} baseline={baseline}
      pending={pending} error={error} busy={busy} save={saveComparison} t={t}/>}
    {error?(compare?null:<div className="warning" role="alert"><CircleAlert/>{error}</div>):!summary.samples?<section className="card empty">
      {pending?t('Odczyt historii…','Reading history…'):t('Brak zapisanych próbek w tym okresie.','No saved samples for this period.')}
    </section>:<>
      <section className="card reportSummary">
        <div><small><ArrowDownLeft/>{t('Pobrano','Received')}</small><strong>{bytes(summary.rx)}</strong></div>
        <div><small><ArrowUpRight/>{t('Wysłano','Sent')}</small><strong>{bytes(summary.tx)}</strong></div>
        <div><small><Timer/>{t('Pomiar transferu','Volume coverage')}</small><strong>{summary.duration?duration(summary.duration):'—'}</strong></div>
        <div><small><Activity/>{t('Próbki','Samples')}</small><strong>{summary.samples}</strong></div>
      </section>
      <section className="card info reportPlot">
        <div className="title"><h2><FileChartColumn/>{t('Transfer według ','Transfer by ')}{hourly?t('godziny','hour'):t('dnia','day')}</h2>
          <div className="legend"><span><i/>RX</span><span><i/>TX</span></div></div>
        <p>{localDate(rows[0].slot.start)}{!hourly?' — '+date:''} · {t('Historia','Retention')} {days} d · {t('szczyt','peak')} {max===1&&summary.rx===null?'—':bytes(Math.max(...rows.flatMap(b=>[b.rx??0,b.tx??0])))}</p>
        <div className="reportBars" role="group" aria-label={t('Wybierz przedział','Select interval')}>
          {rows.map((r,i)=><button type="button" className={r.observed_ms?'':'gap'} key={r.slot.start} onClick={()=>pick(r.slot.start)}
            aria-pressed={selected===r} aria-label={heading(r)+' RX '+bytes(r.rx)+' TX '+bytes(r.tx)} title={heading(r)+' · '+bytes(r.rx)+' / '+bytes(r.tx)}>
            <i style={{height:scale(r.rx)}}/><i style={{height:scale(r.tx)}}/>
            {i%Math.ceil(rows.length/7)===0&&<small>{labelSlot(r.slot,hourly)}</small>}
          </button>)}
        </div>
        {selected&&<div className="focusSlot">
          <div><b>{heading(selected)}</b><p>RX {bytes(selected.rx)} · TX {bytes(selected.tx)} · {selected.observed_ms?duration(selected.observed_ms):'—'}</p></div>
          <div><b>CPU {percent(selected.cpu)} · RAM {percent(selected.ram)}</b>
            <p>{t('Szczyt','Peak')} ↓ {speed(selected.down_peak)} · ↑ {speed(selected.up_peak)}</p></div>
          <button disabled={!selected.count} className="action" onClick={()=>open(selected)}><History/>{t('Próbki','Samples')}</button>
        </div>}
      </section>
      <section className="card table reportTable">
        <div className="title"><h2><Activity/>{t('Obciążenie','Resource usage')}</h2>
          <span>{t('Średnie','Means')} · CPU {percent(summary.cpu)} · RAM {percent(summary.ram)} · GPU {percent(summary.gpu)}</span></div>
        <div className="scroll"><table><thead><tr>{[t('Okres','Period'),'CPU','RAM','GPU','TCP max','RX','TX',t('Próbki','Samples')].map(h=><th key={h}>{h}</th>)}</tr></thead>
          <tbody>{rows.filter(b=>b.count).map(b=><tr key={b.slot.start} className={selected===b?'picked':''}>
            <td><button className="plain" onClick={()=>open(b)}>{heading(b)}</button></td><td>{percent(b.cpu)}</td><td>{percent(b.ram)}</td><td>{percent(b.gpu)}</td>
            <td>{b.tcp_peak??'—'}</td><td>{bytes(b.rx)}</td><td>{bytes(b.tx)}</td><td>{b.count}</td>
          </tr>)}</tbody></table></div>
      </section>
    </>}
    <p className="hint"><CircleAlert/>{t('Tylko zaobserwowane przyrosty liczników do ostatniego zapisu, przypisane do czasu zapisu próbki. Starsze dane, przerwy i reset licznika mogą pozostawić luki. Suma kart może dwukrotnie uwzględniać VPN. Eksport zawiera wyłącznie statystyki. PDF jest w języku angielskim.','Only observed counter changes through the latest save, attributed to the sample end time. Legacy readings, gaps and counter resets may leave missing intervals. VPN traffic can count twice. Exports contain aggregate statistics only. PDF is in English.')}</p>
  </>
}
