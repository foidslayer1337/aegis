import { invoke } from '@tauri-apps/api/core'
import { Play, RotateCw, Server, Square } from 'lucide-react'
import { useEffect, useState } from 'react'
import type { L } from './charts'
import type { CoreStatus } from './model'

export function CoreControls({t,interval,eco,onStatus}:{
  t:L; interval:number; eco:boolean; onStatus:(status:CoreStatus, modeChanged?:boolean)=>void
}){
  const [status,setStatus]=useState<CoreStatus>()
  const [working,setWorking]=useState(false)
  const [error,setError]=useState('')

  useEffect(()=>{
    let active=true
    void invoke<CoreStatus>('core_status').then(value=>{
      if(active){setStatus(value);onStatus(value)}
    }).catch(cause=>{if(active)setError(String(cause))})
    return ()=>{active=false}
  },[onStatus])

  async function change(command:'core_status'|'start_core'|'stop_core'){
    setWorking(true)
    setError('')
    try {
      const state=await invoke<CoreStatus>(command,command==='start_core'?{profile:{interval,eco}}:undefined)
      setStatus(state)
      onStatus(state,command!=='core_status')
    }catch(cause){setError(String(cause))}
    finally{setWorking(false)}
  }

  return <section className="card info coreControls">
    <div className="title">
      <h2><Server/>{t('Monitorowanie w tle','Background monitoring')}</h2>
      <span className="mono" data-core-state={status?.background?'background':status?'desktop':'unknown'}>
        {status?.background?t('W tle','Background'):status?t('Tryb okna','Window mode'):t('Sprawdzanie stanu','Checking status')}
        {status?.background&&status.cadence!==null&&' · '+status.cadence+' s'}
      </span>
    </div>
    <p>{t('Próbkowanie w tle trwa po zamknięciu okna. Próbki trafiają do historii zgodnie z jej retencją. Alerty sesji są wyliczane przez otwarte okno.',
      'Background sampling continues after closing the window. Samples follow history retention. Session alerts are computed by an open window.')}</p>
    <div className="controls">
      {status?.background?<button className="action" disabled={working} onClick={()=>void change('stop_core')}>
        <Square/>{t('Zatrzymaj proces w tle','Stop background process')}
      </button>:<button className="action primary" disabled={working||!status} onClick={()=>void change('start_core')}>
        <Play/>{t('Uruchom w tle','Start in background')}
      </button>}
      <button className="action" disabled={working} onClick={()=>void change('core_status')}>
        <RotateCw/>{t('Odśwież stan','Refresh status')}
      </button>
    </div>
    {status?.background&&<p>{t('Po zatrzymaniu procesu aplikacja wraca do trybu okna.',
      'After stopping the process, the app returns to window mode.')}</p>}
    {working&&<p role="status">{t('Zmieniam tryb próbkowania…','Switching sampling mode…')}</p>}
    {error&&<p role="alert">{t('Błąd monitora','Monitor error')} · {error}</p>}
  </section>
}
