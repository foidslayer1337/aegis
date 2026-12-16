import { useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { BookOpen, Cpu, LoaderCircle, RotateCw, ShieldCheck } from 'lucide-react'
import type { L } from './charts'
import type { Snapshot } from './model'
import { summarize, type Audit } from './review'
import './analyst.css'

type Evidence = {
  cpu_percent: number | null
  ram_percent: number | null
  established_tcp: number | null
  checks_met: number
  checks_review: number
  checks_missing: number
}

function payload(snapshot: Snapshot | undefined, audit: Audit | null): Evidence {
  const stat = summarize(audit?.checks ?? [])
  const rounded = (n: number | null | undefined) => n == null ? null : Math.round(n)
  return {
    cpu_percent: rounded(snapshot?.point.cpu),
    ram_percent: rounded(snapshot?.point.ram),
    established_tcp: snapshot?.point.established ?? null,
    checks_met: stat.met, checks_review: stat.review, checks_missing: stat.unknown
  }
}

export function Analyst({t,s,audit}: {t:L;s:Snapshot | undefined;audit:Audit | null}){
  const [models,setModels] = useState<string[]>()
  const [model,choose] = useState('')
  const [topic,setTopic] = useState('resources')
  const [pending,setPending] = useState(false)
  const [error,setError] = useState('')
  const [preview,setPreview] = useState<Evidence>()
  const [reply,setReply] = useState('')
  const english = t('pl','en') === 'en'
  const reportFailure = (e:unknown) => {
    const code = String(e)
    setError(code === 'ollama-unavailable' ? t('Uruchom Ollama na tym komputerze i użyj domyślnego portu 11434.',
      'Start Ollama on this computer using its default port 11434.') :
      code === 'ollama-timeout' ? t('Upłynął czas oczekiwania na model. Spróbuj lżejszego modelu.',
        'The model timed out. Try a smaller model.') : code)
  }
  async function loadModels(){
    setPending(true)
    setPreview(undefined)
    setError('')
    try {
      const loaded = await invoke<string[]>('analyst_models')
      setModels(loaded)
      choose(loaded[0] ?? '')
    } catch (e) {
      setModels(undefined)
      choose('')
      reportFailure(e)
    } finally { setPending(false) }
  }
  async function run(){
    if(!preview || !model || pending)return
    setPending(true)
    setError('')
    setReply('')
    try { setReply(await invoke<string>('analyst_explain',{model,evidence:preview,topic,english})) }
    catch (e) { reportFailure(e) }
    finally { setPending(false);setPreview(undefined) }
  }
  return <>
    <section className="card info analyst">
      <div className="title">
        <h2><Cpu/>{t('Analityk Ollama','Ollama Analyst')}</h2>
        <button data-models className="action" disabled={pending} onClick={loadModels}>
          {pending ? <LoaderCircle className="spin"/> : <RotateCw/>}
          {t('Sprawdź lokalne modele','List local models')}
        </button>
      </div>
      <p>{t('Analityk wyjaśnia pomiary i wyniki kontroli. Wymaga działającego Ollama z lokalnym modelem GGUF. Ustaw tryb lokalny Ollama przed użyciem.',
        'The analyst explains readings and audit results. It requires a running Ollama instance and a local GGUF model. Enable Ollama local-only mode before use.')}</p>
      <p><ShieldCheck/> 127.0.0.1:11434 · {t('Podgląd danych przed wysłaniem','Review data before sending')}</p>
      {models?.length === 0 && <p role="status">{t('Ollama nie zgłasza zainstalowanych modeli GGUF.','Ollama reports no installed GGUF models.')}</p>}
      {!!models?.length && <div className="controls analystControls">
        <select value={model} aria-label={t('Model lokalny','Local model')} disabled={pending}
          onChange={e=>{choose(e.target.value);setPreview(undefined)}}>
          {models.map(m=><option key={m}>{m}</option>)}
        </select>
        <select value={topic} aria-label={t('Temat','Topic')} disabled={pending}
          onChange={e=>{setTopic(e.target.value);setPreview(undefined)}}>
          <option value="resources">{t('Obciążenie systemu','System load')}</option>
          <option value="audit">{t('Wyniki kontroli','Audit results')}</option>
          <option value="tcp">{t('Połączenia TCP','TCP connections')}</option>
        </select>
        <button data-preview-analyst className="action" disabled={pending || !model} onClick={()=>setPreview(payload(s,audit))}>
          {t('Pokaż dane','Preview data')}
        </button>
      </div>}
      {preview && <div className="analystPreview">
        <pre>{JSON.stringify(preview,null,2)}</pre>
        <div className="controls">
          <button data-run-analyst className="action" disabled={pending} onClick={run}>
            {pending ? t('Wyjaśniam…','Explaining…') : t('Wyślij do Ollama','Send to Ollama')}
          </button>
          <button className="action" disabled={pending} onClick={()=>setPreview(undefined)}>{t('Anuluj','Cancel')}</button>
        </div>
      </div>}
      {!!error && <p role="alert">{error}</p>}
    </section>
    {!!reply && <section className="card info analyst">
      <div className="title">
        <h2><BookOpen/>{t('Wyjaśnienie modelu','Model explanation')}</h2>
        <button className="action" onClick={()=>setReply('')}>{t('Wyczyść','Clear')}</button>
      </div>
      <p>{t('Interpretacja wygenerowana przez model. Może zawierać błędy.','Model-generated explanation. May contain errors.')}</p>
      <p className="analystAnswer">{reply}</p>
    </section>}
  </>
}
