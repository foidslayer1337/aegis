# AEGIS 0.14.0 · Inwentaryzacja sieci

Prywatne wydanie z [instalatorami Windows i Linux](https://github.com/foidslayer1337/aegis/releases/tag/v0.14.0). Kod wydania pochodzi z commita `b2356d6d59a06c10bc2a3d2248ab31904b972013`.

## Co się zmieniło

- Radar ma filtry osiągalności według systemu i pozostałych wpisów z pamięci sąsiadów. Wpisy historyczne mają osobne oznaczenia. Topologia używa aktualnych odczytów i dostępnych tras.
- Po częściowym lub nieudanym odczycie aplikacja zachowuje wcześniejsze obserwacje. Pierwszy pełny odczyt po przerwie odnawia baseline alertów. Czasy w szczegółach oznaczają pierwszy i ostatni wpis zaobserwowany w tej sesji.
- **Urządzenia → Eksport JSON** zapisuje w Pobranych wszystkie wiersze odpowiadające filtrom, również z pozostałych stron radaru. Plik zawiera IPv4/IPv6, MAC, interfejs, lokalną etykietę i zaufanie, czasy obserwacji w milisekundach od epoki Unix oraz zakres odczytu i stan próbkowania.

## Weryfikacja

| Sprawdzenie | Wynik |
| --- | --- |
| Frontend | 43 testy, sprawdzenie typów i build produkcyjny |
| Przeglądarka lokalnie | Próbka kontrolowana, 820 i 1280 px, paginacja eksportu, IPv4/IPv6, etykiety, pauza, częściowy odczyt. Wygenerowany JSON przeszedł następnie przez walidator Rust |
| Rust lokalnie | 6 testów walidatora eksportu i parsera. Pełny build lokalny blokowały biblioteki GTK i GLib, odczyt tras ograniczały uprawnienia netlink |
| Windows i Linux | [Workflow źródłowy](https://github.com/foidslayer1337/aegis/actions/runs/50417528457) |
| Paczki | [Workflow publikacji](https://github.com/foidslayer1337/aegis/actions/runs/50419360852), EXE setup i portable, RPM, AppImage, SHA256SUMS.txt |

## Zakres odczytu

AEGIS odczytuje tablicę sąsiadów systemu. W Linuksie zapasowe źródło ARP dostarcza tylko IPv4. Pełny odczyt dotyczy wpisów widocznych w systemie. Status poza tabelą nie potwierdza, że urządzenie się odłączyło. Pomiary sieci i czasy urządzeń pozostają ograniczone do sesji. Zapisany eksport zawiera lokalne identyfikatory sieciowe.

Pozostałe punkty śledzi [status projektu](../PROJECT_STATUS.md).
