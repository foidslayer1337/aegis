import { BookOpen, History, ShieldCheck, Waypoints } from 'lucide-react'
import type { L } from './charts'
import type { Go } from './views'

export function Help({t,go}:{t:L;go:Go}){
  return <section className="card info help">
    <h2><BookOpen/>{t('Pomoc i dokumentacja','Help and documentation')}</h2>
    <details>
      <summary>{t('Skróty i nawigacja','Keyboard shortcuts and navigation')}</summary>
      <p><kbd>Ctrl K</kbd> {t('otwiera paletę widoków, procesów, urządzeń i akcji. Użyj strzałek i Enter. Escape zamyka wyniki.',
        'opens the palette for views, processes, devices and actions. Use the arrow keys and Enter. Escape closes the results.')}</p>
      <p><kbd>/</kbd> {t('przenosi fokus do filtra bieżącego widoku.','focuses the filter in the current view.')}</p>
      <p><kbd>Tab</kbd> {t('przenosi fokus. Wybrany widok i filtry można zmienić klawiaturą.',
        'moves focus. Views and filters can be selected with the keyboard.')}</p>
    </details>
    <details>
      <summary>{t('Dlaczego transfer różni się od rachunku operatora?','Why can traffic differ from my provider’s meter?')}</summary>
      <p>{t('RX i TX pochodzą z liczników systemu. Ruch tunelu VPN może pojawić się na kilku kartach. Raport obejmuje odcinki obserwowane w trakcie działania aplikacji.',
        'RX and TX come from operating system counters. VPN traffic can appear on multiple adapters. Reports cover the intervals observed while the app was running.')}</p>
      <button className="action" onClick={()=>go('reports')}><History/>{t('Otwórz raporty','Open Reports')}</button>
    </details>
    <details>
      <summary>{t('Jak interpretować mapę i radar?','How should I read the map and radar?')}</summary>
      <p>{t('Mapa pokazuje kraj przypisany do aktywnego zdalnego IP. Urządzenia pochodzą z pamięci sąsiadów. Wpis może pozostać po odłączeniu sprzętu.',
        'The map shows the country associated with an active remote IP. Devices come from the neighbor cache. An entry can outlive a disconnected device.')}</p>
      <button className="action" onClick={()=>go('map')}><Waypoints/>{t('Otwórz mapę','Open map')}</button>
    </details>
    <details>
      <summary>{t('Co oznacza brak wyniku audytu?','What does a missing audit reading mean?')}</summary>
      <p>{t('Źródło może być niedostępne w tej konfiguracji lub dla bieżącego konta. Sprawdź źródło opisane obok wyniku i ustawienia producenta systemu.',
        'A source may be unavailable on this configuration or for this account. Check the source listed by the result and the operating system vendor’s settings.')}</p>
      <button className="action" onClick={()=>go('protection')}><ShieldCheck/>{t('Otwórz ochronę','Open Protection')}</button>
    </details>
    <details>
      <summary>{t('Gdzie są wydania?','Where are the releases?')}</summary>
      <p>{t('Przejdź do Releases w prywatnym repozytorium i sprawdź sumę SHA-256 przed instalacją.',
        'Open Releases in the private repository and verify the SHA-256 digest before installing.')}</p>
      <p className="mono">https://github.com/foidslayer1337/aegis/releases</p>
    </details>
  </section>
}
