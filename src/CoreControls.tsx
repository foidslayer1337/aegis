import { invoke } from '@tauri-apps/api/core'
import { LogIn, Play, RotateCw, Server, Square } from 'lucide-react'
import { useEffect, useState } from 'react'
import type { L } from './charts'
import type { CoreControlStatus, CoreStatus } from './model'

type Command = 'core_status'|'start_core'|'enable_core_login'|'resume_core_login'|'stop_core'

export function CoreControls({t,interval,eco,onStatus}:{
  t:L; interval:number; eco:boolean; onStatus:(status:CoreStatus, modeChanged?:boolean)=>void
}){
  const [status,setStatus]=useState<CoreControlStatus>()
  const [working,setWorking]=useState(false)
  const [error,setError]=useState('')

  useEffect(()=>{
    let active=true
    void invoke<CoreControlStatus>('core_status').then(value=>{
      if(active){setStatus(value);onStatus(value)}
    }).catch(cause=>{if(active)setError(String(cause))})
    return ()=>{active=false}
  },[onStatus])

  async function change(command:Command){
    setWorking(true)
    setError('')
    try {
      const profile=command==='start_core'||command==='enable_core_login'?{profile:{interval,eco}}:undefined
      const state=await invoke<CoreControlStatus>(command,profile)
      setStatus(state)
      onStatus(state,command!=='core_status')
    }catch(cause){
      setError(String(cause))
      const state=await invoke<CoreControlStatus>('core_status').catch(()=>undefined)
      if(state){setStatus(state);onStatus(state)}
    }
    finally{setWorking(false)}
  }

  const login=status?.login??'off'
  const managed=login!=='off'
  const waiting=login==='enabled'&&!status?.background
  return <section className="card info coreControls">
    <div className="title">
      <h2><Server/>{t('Monitorowanie w tle','Background monitoring')}</h2>
      <span className="mono" data-core-state={status?.background?'background':waiting?'waiting':status?'desktop':'unknown'}>
        {status?.background?t('W tle','Background'):waiting?t('Czekam na Core','Waiting for Core'):
          status?t('Tryb okna','Window mode'):t('Sprawdzanie stanu','Checking status')}
        {status?.background&&status.cadence!==null&&' · '+status.cadence+' s'}
      </span>
    </div>
    <p>{t('Próbkowanie w tle trwa po zamknięciu okna. Próbki trafiają do historii zgodnie z jej retencją. Alerty sesji są wyliczane przez otwarte okno.',
      'Background sampling continues after closing the window. Samples follow history retention. Session alerts are computed by an open window.')}</p>
    <div className="controls">
      {status?.background||managed?<button className="action" disabled={working} onClick={()=>void change('stop_core')}>
        <Square/>{managed?t('Wyłącz autostart i zatrzymaj','Disable login startup and stop'):
          t('Zatrzymaj proces w tle','Stop background process')}
      </button>:<button className="action primary" disabled={working||!status} onClick={()=>void change('start_core')}>
        <Play/>{t('Uruchom w tle','Start in background')}
      </button>}
      {!managed&&<button className="action" disabled={working||!status} onClick={()=>void change('enable_core_login')}>
        <LogIn/>{t('Uruchamiaj po zalogowaniu','Start at login')}
      </button>}
      {waiting&&<button className="action primary" disabled={working} onClick={()=>void change('resume_core_login')}>
        <Play/>{t('Wznów Core','Resume Core')}
      </button>}
      <button className="action" disabled={working} onClick={()=>void change('core_status')}>
        <RotateCw/>{t('Odśwież stan','Refresh status')}
      </button>
    </div>
    <p data-core-login={login}>{login==='removing'?t('Dokończ usuwanie autostartu przyciskiem zatrzymania.',
      'Use the stop button to finish removing login startup.'):
      login==='enabled'?t('Autostart i automatyczne wznowienie Core są włączone.',
        'Login startup and automatic Core recovery are enabled.'):
      t('Autostart uruchamia Core na tym koncie przy logowaniu i po awarii.',
        'Login startup runs Core under this account at sign-in and after a failure.')}</p>
    {working&&<p role="status">{t('Zmieniam tryb próbkowania…','Switching sampling mode…')}</p>}
    {error&&<p role="alert">{t('Błąd monitora','Monitor error')} · {error}</p>}
  </section>
}
