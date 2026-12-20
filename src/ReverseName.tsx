import { invoke } from '@tauri-apps/api/core'
import { Network } from 'lucide-react'
import { useState } from 'react'
import type { L } from './charts'

type Reading={
  address:string
  observed_at:number
  outcome:'named'|'no_name'|'temporary'|'unavailable'|'timed_out'
  name:string|null
}

export function ReverseName({adapter,addresses,current,t}:{
  adapter:string; addresses:string[]; current:boolean; t:L
}){
  const [open,setOpen]=useState(false)
  const [selection,setSelection]=useState('')
  const [reading,setReading]=useState<Reading>()
  const [working,setWorking]=useState(false)
  const [error,setError]=useState('')
  const choices=addresses.filter(ip=>!/^fe[89ab][0-9a-f]:/i.test(ip))
  const selected=choices.includes(selection)?selection:choices[0]
  const result=reading?.address===selected?reading:undefined

  const resolve=async()=>{
    if(!selected||!current||working)return
    setWorking(true)
    setReading(undefined)
    setError('')
    try {setReading(await invoke<Reading>('resolve_device_name',{adapter,address:selected}))}
    catch(cause){
      switch(String(cause)){
        case 'no-recent-neighbor-reading':
          setError(t('Brak świeżego wpisu sąsiada. Wznów pomiary i odśwież radar.',
            'No recent neighbor entry. Resume sampling and refresh the Radar.'))
          break
        case 'resolver-busy':
          setError(t('System nadal kończy poprzedni odczyt.','The OS is still finishing the previous lookup.'))
          break
        default:
          setError(t('Nie udało się uruchomić resolvera.','Could not start the resolver.'))
      }
    }finally{setWorking(false)}
  }
  const labels={
    named:t('Nazwa z resolvera systemowego','Name from the system resolver'),
    no_name:t('Resolver nie zwrócił nazwy','The resolver returned no name'),
    temporary:t('Chwilowy błąd resolvera','Temporary resolver failure'),
    unavailable:t('Wynik niedostępny','Result unavailable'),
    timed_out:t('Brak odpowiedzi w ciągu 8 s','No answer within 8 s')
  }
  return <div className="hostsEvidence resolverEvidence">
    <button className="action" aria-expanded={open} type="button" onClick={()=>setOpen(!open)}>
      <Network/>{t('Reverse lookup','Reverse lookup')}
    </button>
    {open&&<>
      <p>{t('System może wysłać zapytanie o wybrany adres do skonfigurowanego resolvera.',
        'The OS may send a query for the selected address to its configured resolver.')}</p>
      {selected?<div className="controls">
        <select aria-label={t('Adres do sprawdzenia','Address to resolve')} value={selected} disabled={working}
          onChange={event=>{setSelection(event.target.value);setError('')}}>
          {choices.map(ip=><option key={ip}>{ip}</option>)}
        </select>
        <button className="action" disabled={working||!current} onClick={()=>void resolve()} type="button">
          {t('Zapytaj resolver','Query resolver')}
        </button>
      </div>:<p>{t('Adres IPv6 link-local wymaga wyboru zakresu interfejsu.',
        'An IPv6 link-local address requires an interface scope.')}</p>}
      {!current&&<p>{t('Potrzebny jest wpis z bieżącej tabeli sąsiadów.','A current neighbor entry is required.')}</p>}
      {working&&<p role="status">{t('Oczekiwanie na resolver…','Waiting for the resolver…')}</p>}
      {error&&<p role="alert">{error}</p>}
      {result&&<div data-reverse-name>
        <p>{labels[result.outcome]} · {new Date(result.observed_at).toLocaleTimeString(t('pl-PL','en-GB'))}</p>
        {result.name&&<p className="mono">{result.name}</p>}
      </div>}
    </>}
  </div>
}
