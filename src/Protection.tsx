import { useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { Download, ArrowRight, CircleCheck, CircleHelp, CircleAlert, LoaderCircle, RotateCw, ShieldCheck, Globe, Trash2 } from 'lucide-react'
import { clock, type L } from './charts'
import { compareAudits, compareDns, outcome, summarize, type Check, type CheckId, type Audit, type Dns } from './review'
import type { Go } from './views'

// Results stay in the window. A failed refresh never substitutes the previous reading.
export function useReading<T>(command:'read_checks'|'read_dns'){
  const [data,setData]=useState<T|null>(null)
  const [before,setBefore]=useState<T|null>(null)
  const [busy,setBusy]=useState(false)
  const [error,setError]=useState('')
  const clear=()=>{setData(null);setBefore(null);setError('')}
  const discard=async()=>{
    if(command==='read_checks'){
      try{await invoke('clear_checks')}catch(e){setError(String(e));return}
    }
    clear()
  }
  const refresh=async()=>{
    if(busy)return
    setBusy(true);setError('')
    try{
      const latest=await invoke<T>(command)
      setBefore(data);setData(latest)
    }catch(e){clear();setError(String(e))}
    finally{setBusy(false)}
  }
  return {data,before,busy,error,clear:discard,refresh}
}

type Reading<T>=ReturnType<typeof useReading<T>>
function actions<T>(state:Reading<T>,t:L,label:string){
  return <div className="controls">
    {state.data&&<button className="icon" data-clear disabled={state.busy} aria-label={t('Wyczyść wynik','Clear reading')} title={t('Wyczyść wynik','Clear reading')} onClick={state.clear}><Trash2/></button>}
    <button className="action primary" data-read disabled={state.busy} onClick={state.refresh}>
      {state.busy?<LoaderCircle className="spin"/>:<RotateCw/>}
      {state.busy?t('Odczyt…','Reading…'):state.data?t('Odśwież','Refresh'):label}</button>
  </div>
}
function Failure({message,t}:{message:string;t:L}){
  if(!message)return null
  return <div className="warning" role="alert"><CircleAlert/>{message==='query-busy'?
    t('Trwa inny odczyt. Spróbuj za chwilę.','Another check is running. Please retry shortly.'):
    t('Nie udało się odczytać danych. Spróbuj ponownie.','Could not read the data. Try again.')} · {message}</div>
}

function description(id:CheckId,t:L){
  const firewall=t('Sprawdź ten profil w ustawieniach zapory Windows i potwierdź, czy ochronę zapewnia inne oprogramowanie.','Review this Windows Firewall profile and check for other firewall software.')
  const names:Record<CheckId,[string,string]>={
    standard:[t('Zwykłe uprawnienia AEGIS','Standard AEGIS privileges'),t('Do pomiarów wystarcza konto bez podwyższonych uprawnień. Zamknij aplikację i uruchom ją standardowo.','Monitoring works without elevation. Close the app and reopen it normally.')],
    domain:[t('Zapora · domena','Firewall · domain'),firewall],
    private:[t('Zapora · sieć prywatna','Firewall · private'),firewall],
    public:[t('Zapora · sieć publiczna','Firewall · public'),firewall],
    defender:[t('Defender · ochrona w czasie rzeczywistym','Defender · real-time protection'),t('Sprawdź ochronę przed wirusami w aplikacji Zabezpieczenia Windows.','Check virus protection in Windows Security.')],
    aslr:[t('Pełna losowość adresów pamięci','Full address space randomization'),t('Sprawdź zgodność ustawień ASLR z zaleceniami Twojej dystrybucji.','Review ASLR settings against your distribution guidelines.')],
    symlinks:[t('Ochrona dowiązań symbolicznych','Symbolic link protection'),t('Sprawdź ustawienia ochrony dowiązań w katalogach współdzielonych.','Review symbolic link protections in shared directories.')],
    hardlinks:[t('Ochrona dowiązań twardych','Hard link protection'),t('Porównaj ochronę dowiązań twardych z domyślną konfiguracją systemu.','Compare hard link protection with the OS defaults.')],
    secureboot:[t('Secure Boot','Secure Boot'),t('Sprawdź stan w UEFI oraz zgodność instalacji i dysku z wymaganiami producenta.','Review firmware status and platform requirements with your system vendor.')],
    selinux:[t('SELinux · wymuszanie reguł','SELinux · enforcing mode'),t('Sprawdź politykę SELinux w swojej dystrybucji.','Check your distribution’s SELinux policy.')]
  }
  return names[id]
}

function CheckComparison({before,after,t}:{before:Audit;after:Audit;t:L}){
  const {changed,scopeChanged}=compareAudits(before,after)
  const status=(check:Check)=>{
    if(check.value===null)return t('Brak odczytu','No reading')
    return String(check.value)+' · '+(outcome(check)==='met'?t('Spełnione','Met'):t('Sprawdź','Review'))
  }
  return <section className="card info auditComparison">
    <div className="title"><h2><RotateCw/>{t('Porównanie odczytów','Compare readings')}<em>{changed.length}</em></h2></div>
    <p>{new Date(before.at).toLocaleString()} → {new Date(after.at).toLocaleString()}</p>
    {!!changed.length?<div className="scroll"><table>
      <thead><tr><th scope="col">{t('Kontrola','Check')}</th><th scope="col">{t('Poprzednio','Before')}</th><th scope="col">{t('Teraz','Now')}</th></tr></thead>
      <tbody>{changed.map(entry=><tr key={entry.after.id}>
        <td>{description(entry.after.id,t)[0]}</td>
        <td>{status(entry.before)}</td><td>{status(entry.after)}</td>
      </tr>)}</tbody>
    </table></div>:<p>{t('Brak różnic w porównywalnych odczytach.','No differences in comparable readings.')}</p>}
    {!!scopeChanged.length&&<p>
      {t('Źródło lub zakres zmienił się dla','Source or scope changed for')} {scopeChanged.map(id=>description(id,t)[0]).join(', ')}.
    </p>}
  </section>
}

function CheckRow({c,t}:{c:Check;t:L}){
  const [name,advice]=description(c.id,t)
  const result=outcome(c)
  const Icon=result==='met'?CircleCheck:result==='unknown'?CircleHelp:CircleAlert
  const flag={met:t('Spełnione','Met'),review:t('Sprawdź','Review'),unknown:t('Brak odczytu','No reading')}[result]
  const unavailable=c.id==='selinux'?t('System może używać innego mechanizmu ochrony.','Your distribution may use another protection mechanism.'):
    c.id==='defender'?t('Brak potwierdzenia aktywnego trybu Defendera. Inny antywirus może obsługiwać ochronę.','Defender in active mode was not confirmed. Another antivirus may be responsible.'):
    t('Źródło jest niedostępne lub wynik jest niejednoznaczny.','The source is unavailable or inconclusive.')
  const format=(n:number)=>c.id==='aslr'?String(n):c.id==='standard'?(n?t('zwykłe','standard'):t('podwyższone','elevated')):
    n?t('włączone','enabled'):t('wyłączone','disabled')
  return <div className={'checkRow '+result}>
    <Icon/><div><b>{name}</b>
      <p>{c.value===null?unavailable:
        t('Odczytano ','Observed ')+format(c.value)+' · '+t('oczekiwano ','expected ')+format(c.expected)}</p>
      {result==='review'&&<p className="tip">{advice}</p>}
      <code>{c.source}</code></div>
    <span>{flag}</span>
  </div>
}

export function Protection({reading,t,go,notify}:{reading:Reading<Audit>;t:L;go:Go;notify:(msg:string)=>void}){
  const {data}=reading
  const [format,setFormat]=useState('pdf')
  const [saving,setSaving]=useState(false)
  const save=async()=>{
    if(!data||saving)return
    setSaving(true)
    try{
      const path=await invoke<string>('export_audit',{at:data.at,format})
      notify(t('Zapisano plik ','Saved file ')+path)
    }catch(e){notify(String(e))}finally{setSaving(false)}
  }
  const stats=summarize(data?.checks??[])
  const ratio=stats.total?stats.met/stats.total*100:0
  return <>
    <section className="card info checkHero">
      <div className="checkGauge" style={{background:'conic-gradient(var(--accent) '+ratio+'%, #ffffff12 0)'}}>
        <div>{data?<strong>{stats.met}<small> / {stats.total}</small></strong>:<ShieldCheck/>}
          <span>{data?t('spełnione','met'):t('bez wyniku','no result')}</span></div>
      </div>
      <div><h2>{data?t('Wynik kontroli lokalnych','Local check results'):t('Sprawdź ustawienia ochrony','Review protection settings')}</h2>
        <p>{data?t('Zweryfikowano ','Verified ')+stats.verified+' / '+stats.total+' · '+t('Do sprawdzenia ','Review ')+stats.review+' · '+t('Brak danych ','Unknown ')+stats.unknown:
          t('Jednorazowy odczyt wybranych ustawień systemu. AEGIS niczego nie zmieni i nie poprosi o prawa administratora.','Read selected settings once. AEGIS changes nothing and requests no administrator privileges.')}</p>
        {data&&<time>{t('Ostatni odczyt','Last read')} · {new Date(data.at).toLocaleDateString()} · {clock(data.at)}</time>}
      </div>
      {actions(reading,t,t('Sprawdź teraz','Check now'))}
    </section>
    <Failure message={reading.error} t={t}/>
    {reading.before&&data&&<CheckComparison t={t} before={reading.before} after={data}/>}
    {data&&<section className="card info checkList">
      <div className="title">
        <h2><ShieldCheck/>{t('Ustawienia systemu','System settings')}</h2>
        <div className="controls">
          <select aria-label={t('Format audytu','Audit format')} value={format} onChange={e=>setFormat(e.target.value)}>
            <option value="pdf">PDF</option><option value="json">JSON</option><option value="csv">CSV</option>
          </select>
          <button data-export-audit className="action" disabled={saving||reading.busy} onClick={save}><Download/>{t('Zapisz audyt','Save audit')}</button>
        </div>
      </div>
      {[...data.checks].sort((a,b)=>['review','unknown','met'].indexOf(outcome(a))-['review','unknown','met'].indexOf(outcome(b)))
        .map(c=><CheckRow key={c.id} c={c} t={t}/>)}
    </section>}
    <section className="card info">
      <div className="title"><h2><CircleHelp/>{t('Zakres kontroli','Scope of checks')}</h2>
        <button className="link" onClick={()=>go('diagnostics')}>{t('Diagnostyka DNS','DNS diagnostics')}<ArrowRight/></button></div>
      <p>{t('Każda spełniona kontrola daje jeden punkt. Brak danych pozostaje osobną kategorią. Miernik dotyczy tylko wymienionych ustawień. Nie sprawdza skuteczności reguł zapory, innych antywirusów ani obecności złośliwych plików.','Each met check earns one point. Missing results are shown separately. The gauge covers only the listed settings. It cannot verify firewall rule effectiveness, other antivirus products or the absence of malware.')}</p>
      <p>{t('Wynik pozostaje w pamięci do wyczyszczenia lub zamknięcia aplikacji.','Results stay in memory until cleared or the application closes.')}</p>
    </section>
  </>
}

export function DnsCard({reading,t}:{reading:Reading<Dns>;t:L}){
  const {data,before}=reading
  const diff=data?compareDns(before,data):null
  return <section className="card info dnsCard">
    <div className="title"><h2><Globe/>{t('Serwery DNS','DNS servers')}{data&&<em>{data.servers.length}</em>}</h2>
      {actions(reading,t,t('Odczytaj DNS','Read DNS'))}</div>
    <p>{t('Odczyt na żądanie. AEGIS nie wysyła zapytań DNS i nie zbiera nazw odwiedzanych stron. Przeglądarki, VPN i szyfrowany DNS mogą korzystać z innych serwerów.','On demand only. AEGIS makes no DNS queries and collects no visited domains. Browsers, VPNs and encrypted DNS can use different servers.')}</p>
    <Failure message={reading.error} t={t}/>
    {data&&<>
      <p className="dnsMeta">{data.source} · {clock(data.at)} · {data.partial?t('Częściowy odczyt','Partial reading'):diff?
        t('Zmiany od ','Changes since ')+clock(before!.at)+' · +'+diff.added.length+' / −'+diff.removed.length:
        t('Punkt odniesienia','Baseline')}</p>
      {!data.servers.length&&<p>{t('Źródło nie zwróciło adresów serwerów.','No server addresses returned by this source.')}</p>}
      {data.servers.map(s=><div key={s.adapter+'|'+s.ip} className="row addressRow dnsServer">
        <b>{s.adapter}</b><span>
          {diff?.added.includes(s)&&<em>{t('Nowy','Added')}</em>}
          {(/^127\./.test(s.ip)||s.ip==='::1')&&<em>{t('Lokalny','Local')}</em>}
          <code>{s.ip}</code></span>
      </div>)}
      {diff?.removed.map(s=><div key={s.adapter+'|'+s.ip} className="row addressRow dnsRemoved"><b>{s.adapter}</b>
        <span>{t('Usunięto','Removed')} · <code>{s.ip}</code></span></div>)}
      <p>{t('Porównanie uwzględnia adres i źródło z dwóch pełnych odczytów, pomija kolejność. Zmiana może wynikać z przełączenia sieci. Wyniki są tylko w pamięci.','Compares server and source across two complete readings, ignoring order. A network switch can cause changes. Readings are held only in memory.')}</p>
    </>}
  </section>
}
