import { useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { ArrowUpRight, ScanSearch, Search } from 'lucide-react'
import type { L } from './charts'
import type { Go } from './views'
import { regionName } from './places'
import './ip-intelligence.css'

type IpInfo = {
  ip: string
  family: 4 | 6
  scope: 'public' | 'private' | 'loopback' | 'special'
  country: string | null
  autonomous_system: { number: number; name: string | null; range_start: string; range_end: string } | null
}
type Request = { input: string }
type Result = { request: Request } & ({ info: IpInfo } | { error: string })

export function IpIntelligence({ initial, t, go }: { initial: string; t: L; go: Go }) {
  const [input, setInput] = useState(initial)
  const [request, setRequest] = useState<Request | null>(() => initial ? { input: initial } : null)
  const [finished, setFinished] = useState<Result | null>(null)
  const result = finished?.request === request ? finished : null
  const pending = request !== null && result === null
  const label = regionName(t)
  useEffect(() => {
    if (!request) return
    let active = true
    void invoke<IpInfo>('inspect_ip', request)
      .then(info => { if (active) setFinished({ request, info }) })
      .catch(error => { if (active) setFinished({ request, error: String(error) }) })
    return () => { active = false }
  }, [request])

  return <section className="card ipIntelligence">
    <h2><ScanSearch/>{t('Sprawdź adres','Look up an address')}</h2>
    <form className="ipLookup" onSubmit={event => {
      event.preventDefault()
      if (input.trim()) setRequest({ input: input.trim() })
    }}>
      <label className="filter"><Search/><input autoComplete="off" spellCheck={false} type="search" maxLength={96}
        placeholder="IPv4 / IPv6" aria-label={t('Adres IP','IP address')} value={input} onChange={event => setInput(event.target.value)}/></label>
      <button className="action" disabled={!input.trim()}>{t('Sprawdź','Look up')}</button>
    </form>
    <p>{t('Wpisz IPv4, IPv6 albo adres z portem. Wyszukiwanie działa offline.', 'Enter IPv4, IPv6 or an endpoint with a port. Lookup runs offline.')}</p>
    {pending && <p role="status">{t('Sprawdzanie…','Looking up…')}</p>}
    {result && 'error' in result && <p className="warning" role="alert">
      {result.error === 'invalid-ip'
        ? t('Wpisz poprawny adres IPv4 lub IPv6.','Enter a valid IPv4 or IPv6 address.')
        : t('Nie udało się odczytać lokalnego indeksu.','Could not read the local index.')+' '+result.error}
    </p>}
    {result && 'info' in result && <div className="ipResult" aria-live="polite">
      <div className="ipResultTitle">
        <h3>{result.info.ip} <span>IPv{result.info.family}</span></h3>
        <button className="action" onClick={()=>go('connections','ip:'+result.info.ip)}>
          {t('Pokaż połączenia','Show connections')}<ArrowUpRight/>
        </button>
      </div>
      <dl>
        <div><dt>{t('Zakres adresu','Address scope')}</dt><dd>{label(result.info.scope)}</dd></div>
        <div><dt>{t('Przypisanie kraju','Country attribution')}</dt><dd>{result.info.country ? label(result.info.country)+' · '+result.info.country : '—'}</dd></div>
        <div><dt>ASN</dt><dd>{result.info.autonomous_system ? 'AS'+result.info.autonomous_system.number : '—'}</dd></div>
        <div><dt>{t('Nazwa operatora AS','AS organization')}</dt><dd>{result.info.autonomous_system?.name ?? '—'}</dd></div>
        {result.info.autonomous_system && <div className="asRange">
          <dt>{t('Przedział IP w bazie ASN','IP range in the ASN index')}</dt>
          <dd className="mono">{result.info.autonomous_system.range_start} – {result.info.autonomous_system.range_end}</dd>
        </div>}
      </dl>
      <p>{result.info.scope === 'public'
        ? t('Kraj i operator pochodzą z dołączonych baz. VPN, usługi chmurowe i współdzielone adresy mogą wpływać na przypisanie.', 'Country and operator come from bundled databases. VPNs, cloud services and shared IPs can affect attribution.')
        : t('Adres ma zakres lokalny lub specjalny. Pola kraju i operatora są puste.', 'The address has local or special scope. Country and operator are unavailable.')}</p>
      <small>DB-IP Country Lite · CC BY 4.0 · IPtoASN · PDDL 1.0</small>
    </div>}
  </section>
}
