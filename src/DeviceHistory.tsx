import { invoke } from '@tauri-apps/api/core'
import { ChevronLeft, ChevronRight, Download, History, RotateCw, Search, Trash2 } from 'lucide-react'
import { useEffect, useState } from 'react'
import type { L } from './charts'
import { identity, type Profile } from './lan'

type Settings = {days:number; buckets:number; oldest:number|null; capacity:number}
type Device = {adapter:string; mac:string; first:number; last:number; observations:number; partial:number}
type Page = {rows:Device[]; more:boolean}
type Bucket = {hour:number; first:number; last:number; observations:number; partial:number}
type Props = {t:L; profiles:Profile[]; notify:(message:string)=>void; target?:Pick<Device,'adapter'|'mac'>}

export function DeviceHistory({t,profiles,notify,target}:Props) {
  const [open,setOpen]=useState(!!target)
  return <section className="card info deviceHistory" id="device-history">
    <div className="title">
      <h2><History/>{t('Archiwum urządzeń','Device archive')}</h2>
      <button className="action" aria-expanded={open} onClick={()=>setOpen(!open)}>
        {open?t('Zwiń','Collapse'):t('Otwórz archiwum','Open archive')}
      </button>
    </div>
    {open&&<ArchiveBody t={t} profiles={profiles} notify={notify} target={target}/>}
  </section>
}

function ArchiveBody({t,profiles,notify,target}:Props) {
  const [settings,setSettings]=useState<Settings>()
  const [desired,setDesired]=useState(0)
  const [rows,setRows]=useState<Page>({rows:[],more:false})
  const [selected,setSelected]=useState<{row:Device; buckets:Bucket[]}>()
  const [input,setInput]=useState(target?.mac??'')
  const [query,setQuery]=useState(target?.mac??'')
  const [page,setPage]=useState(0)
  const [busy,setBusy]=useState(true)
  const [error,setError]=useState('')
  const [confirm,setConfirm]=useState<'clear'|'retention'>()

  const resetError=(cause:unknown)=>setError(String(cause))
  const stamp=(at:number)=>new Date(at).toLocaleString(t('pl-PL','en-GB'))
  const display=(row:Device)=>profiles.find(p=>p.id===identity(row.adapter,row.mac))?.name||row.mac

  useEffect(()=>{
    let active=true
    async function open(){
      try {
        const prefs=await invoke<Settings>('device_history_settings')
        if(!active)return
        setSettings(prefs)
        setDesired(prefs.days)
        if(!prefs.days)return
        const initial=await invoke<Page>('list_device_history',{query:target?.mac??'',page:0})
        if(!active)return
        setRows(initial)
        const row=initial.rows.find(r=>r.adapter===target?.adapter&&r.mac===target.mac)
        if(row){
          const buckets=await invoke<Bucket[]>('read_device_timeline',{adapter:row.adapter,mac:row.mac})
          if(active)setSelected({row,buckets})
        }
      }catch(cause){if(active)setError(String(cause))}
      finally{if(active)setBusy(false)}
    }
    void open()
    return ()=>{active=false}
  },[target])

  async function run(action:()=>Promise<void>){
    setBusy(true)
    setError('')
    try {await action()}
    catch(cause){resetError(cause)}
    finally{setBusy(false)}
  }

  async function load(filter:string, index:number, prefs:Settings){
    const result=prefs.days?await invoke<Page>('list_device_history',{query:filter,page:index}):{rows:[],more:false}
    if(index>0&&!result.rows.length){
      await load(filter,0,prefs)
      return
    }
    setRows(result)
    setQuery(filter)
    setPage(index)
    setSelected(undefined)
  }

  const refresh=(filter:string,index:number)=>run(async()=>{
    const prefs=await invoke<Settings>('device_history_settings')
    if(!settings)setDesired(prefs.days)
    setSettings(prefs)
    await load(filter,index,prefs)
  })

  const configure=(days:number,clear:boolean)=>run(async()=>{
    const prefs=await invoke<Settings>('configure_device_history',{days,clear})
    setSettings(prefs)
    setDesired(prefs.days)
    setRows({rows:[],more:false})
    setSelected(undefined)
    setConfirm(undefined)
    await load(query,0,prefs)
  })

  const timeline=(row:Device)=>run(async()=>{
    setSelected(undefined)
    const buckets=await invoke<Bucket[]>('read_device_timeline',{adapter:row.adapter,mac:row.mac})
    setSelected({row,buckets})
  })

  const exportHistory=()=>run(async()=>{
    const file=await invoke<string>('export_device_history')
    notify(t('Zapisano plik ','Saved file ')+file)
  })

  return <>
    <p>{t('Po włączeniu AEGIS zapisuje MAC, interfejs i czas obserwacji w lokalnej bazie. Archiwum ma własną retencję. Odczyty opisują wpisy z tabeli sąsiadów systemu.',
      'When enabled, AEGIS stores MAC addresses, interfaces and observation times in its local database. The archive has its own retention. Readings describe entries in the OS neighbor table.')}</p>
    <div className="controls archiveControls">
      <label>{t('Retencja archiwum','Archive retention')}
        <select value={desired} disabled={busy||!settings} onChange={event=>{setDesired(Number(event.target.value));setConfirm(undefined)}}>
          <option value={0}>{t('Wyłączone','Off')}</option>
          <option value={1}>{t('1 dzień','1 day')}</option>
          <option value={7}>{t('7 dni','7 days')}</option>
          <option value={30}>{t('30 dni','30 days')}</option>
        </select>
      </label>
      <button className="action primary" disabled={busy||!settings||desired===settings.days} onClick={()=>{
        if(settings&&desired<settings.days)setConfirm('retention')
        else void configure(desired,false)
      }}>{t('Zapisz retencję','Save retention')}</button>
      <button className="action" disabled={busy} onClick={()=>void refresh(query,page)}><RotateCw/>{t('Odśwież','Refresh')}</button>
      {!!settings?.days&&<button className="action" disabled={busy||!settings.buckets} onClick={()=>setConfirm('clear')}>
        <Trash2/>{t('Wyczyść archiwum','Clear archive')}
      </button>}
    </div>
    {confirm&&<div className="confirm">
      <p>{confirm==='clear'?t('Usunąć zapisane obserwacje i kontynuować zbieranie?','Delete stored observations and keep collecting?'):
        desired===0?t('Wyłączyć zapisywanie i usunąć całe archiwum?','Turn off collection and delete the archive?'):
          t('Skrócić retencję i usunąć obserwacje poza nowym zakresem?','Shorten retention and delete entries outside the new window?')}</p>
      <button className="action" disabled={busy} onClick={()=>void configure(confirm==='clear'?(settings?.days??0):desired,confirm==='clear')}>
        {t('Potwierdź','Confirm')}
      </button>{' '}
      <button className="action" disabled={busy} onClick={()=>setConfirm(undefined)}>{t('Anuluj','Cancel')}</button>
    </div>}
    {!!error&&<p role="alert">{t('Błąd archiwum','Archive error')} · {error}</p>}
    {busy&&<p role="status">{t('Przetwarzanie…','Working…')}</p>}
    {!!settings?.days&&<>
      <div className="archiveSummary mono">
        <span>{t('Godziny urządzeń','Device hours')} · {settings.buckets.toLocaleString()} / {settings.capacity.toLocaleString()}</span>
        {settings.oldest!==null&&<span>{t('Najstarszy wpis','Oldest entry')} · {stamp(settings.oldest)}</span>}
      </div>
      <p>{t('Po osiągnięciu limitu miejsca najstarsze godziny urządzeń wypadają wcześniej.',
        'At capacity, the oldest device hours expire sooner.')}</p>
      <form className="controls archiveControls" onSubmit={event=>{event.preventDefault();void refresh(input.trim(),0)}}>
        <label className="filter"><Search/><input type="search" maxLength={128}
          aria-label={t('Szukaj w archiwum','Search archive')} placeholder={t('MAC lub interfejs','MAC or interface')}
          value={input} onChange={event=>setInput(event.target.value)}/></label>
        <button className="action" disabled={busy} type="submit">{t('Szukaj','Search')}</button>
        <button className="action" type="button" disabled={busy||!settings.buckets} onClick={()=>void exportHistory()}
          title={t('Podsumowanie całego archiwum według dni UTC. Zawiera wyłącznie liczniki.','Whole-archive totals by UTC day. Contains counts only.')}>
          <Download/>{t('Podsumowanie CSV','Summary CSV')}
        </button>
      </form>
      {rows.rows.length?<div className="scroll"><table>
        <thead><tr>{[t('Urządzenie','Device'),t('Interfejs','Interface'),t('Pierwszy wpis','First listed'),
          t('Ostatni wpis','Last listed'),t('Odczyty','Readings')].map(heading=><th key={heading}>{heading}</th>)}</tr></thead>
        <tbody>{rows.rows.map(row=><tr key={identity(row.adapter,row.mac)}>
          <td><button className="plain mono" disabled={busy} onClick={()=>void timeline(row)}>{display(row)}</button></td>
          <td>{row.adapter}</td><td className="mono">{stamp(row.first)}</td><td className="mono">{stamp(row.last)}</td>
          <td className="mono">{row.observations}{row.partial>0&&<small> · {row.partial} {t('częściowych','partial')}</small>}</td>
        </tr>)}</tbody>
      </table></div>:<p>{t('Brak pasujących zapisanych obserwacji.','No stored observations match.')}</p>}
      {(page>0||rows.more)&&<div className="pager">
        <button disabled={busy||page===0} aria-label={t('Poprzednia strona archiwum','Previous archive page')}
          onClick={()=>void refresh(query,page-1)}><ChevronLeft/></button>
        {page+1}
        <button disabled={busy||!rows.more} aria-label={t('Następna strona archiwum','Next archive page')}
          onClick={()=>void refresh(query,page+1)}><ChevronRight/></button>
      </div>}
      {selected&&<div className="deviceTimeline" data-device-timeline>
        <h3>{display(selected.row)} <small>· {selected.row.adapter}</small></h3>
        <p>{t('Do 72 ostatnich godzin z wpisami. Luki w osi czasu oznaczają brak zapisanej obserwacji.',
          'Up to 72 most recent hours with entries. Gaps indicate missing recorded observations.')}</p>
        {selected.buckets.length?<ol>{selected.buckets.map(bucket=><li key={bucket.hour}>
          <span className="mono">{stamp(bucket.first)} → {stamp(bucket.last)}</span>
          <span>{bucket.observations} {t('odczyty','readings')}{bucket.partial>0&&
            <small> · {bucket.partial} {t('częściowych','partial')}</small>}</span>
        </li>)}</ol>:<p>{t('Brak wpisów w zachowanym zakresie.','No entries in the retained window.')}</p>}
      </div>}
    </>}
  </>
}
