import './settings-backup.css'
import { useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { DatabaseBackup, Download } from 'lucide-react'
import type { L } from './charts'
import type { Rules } from './alerts'
import { maxBackup, pack, unpack, type Backup, type Settings } from './backup'

type Props = {
  t:L;cfg:Settings;rules:Rules
  apply:(b:Backup)=>void;notify:(msg:string)=>void
}

export function SettingsBackup({t,cfg,rules,apply,notify}:Props){
  const [backup,setBackup] = useState<Backup>()
  const [fileName,setFileName] = useState('')
  const [error,setError] = useState('')
  const [busy,wait] = useState(false)
  const save = async()=>{
    wait(true)
    setError('')
    try {
      const path = await invoke<string>('export_settings',{backup:pack(cfg,rules)})
      notify(t('Zapisano plik ','Saved file ')+path)
    } catch(e) { setError(String(e)) }
    finally { wait(false) }
  }
  const open = async(file:File | undefined)=>{
    if(!file)return
    wait(true)
    setError('')
    setBackup(undefined)
    try{
      if(file.size > maxBackup)throw Error('size')
      setBackup(unpack(await file.text()))
      setFileName(file.name)
    }catch{ setError(t('Nieprawidłowy plik ustawień AEGIS.','Invalid AEGIS settings file.')) }
    finally{wait(false)}
  }
  return <section className="card info settingsBackup">
    <div className="title">
      <h2><DatabaseBackup/>{t('Kopia ustawień','Settings backup')}</h2>
      <button data-export-settings className="action" disabled={busy} onClick={save}><Download/>JSON</button>
    </div>
    <p>{t('Przenosi preferencje wyglądu, próbkowania i alertów. Historia, dane urządzeń i reguły retencji pozostają w obecnym profilu.',
      'Transfers appearance, sampling and alert preferences. History, device labels and retention stay in the current profile.')}</p>
    <label className="backupFile">{t('Otwórz kopię ustawień','Open settings backup')}
      <input data-open-settings disabled={busy} type="file" accept=".json,application/json" onChange={e=>{
        void open(e.currentTarget.files?.[0])
        e.currentTarget.value=''
      }}/>
    </label>
    {backup && <div className="warning">
      <div>
        <b>{fileName}</b>
        <p>{backup.settings.en?'EN':'PL'} · {backup.settings.color} · {backup.settings.interval} s · {backup.settings.eco?'ECO':'STD'}</p>
        <p>{t('Powiadomienia','Notifications')} · {backup.alerts.enabled?t('włączone','enabled'):t('wyłączone','disabled')}</p>
      </div>
      <button data-apply-settings onClick={()=>{try{apply(backup);setBackup(undefined)}catch(e){setError(String(e))}}}>
        {t('Przywróć ustawienia','Restore settings')}
      </button>
      <button onClick={()=>setBackup(undefined)}>{t('Anuluj','Cancel')}</button>
    </div>}
    {!!error && <p role="alert">{error}</p>}
  </section>
}
