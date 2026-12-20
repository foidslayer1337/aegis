# AEGIS 0.14.2 · Archiwum urządzeń

[Prywatne wydanie z paczkami Windows i Linux](https://github.com/foidslayer1337/aegis/releases/tag/v0.14.2) zbudowano z commita `5cba256082811ae336a38cb33cbce76de828f5b3`.

## Archiwum

W **Urządzenia → Archiwum urządzeń** ustaw 1, 7 albo 30 dni. Archiwum jest domyślnie wyłączone. Po włączeniu zapisuje lokalnie MAC, interfejs i czas obserwacji w tabeli sąsiadów systemu. Dane są grupowane godzinowo i przechodzą między uruchomieniami aplikacji. Łączny limit wynosi 12 000 godzin urządzeń. Brak wpisu oznacza brak zachowanej obserwacji.

Z radaru przejdziesz do osi czasu przyciskiem **Pokaż w archiwum**. W samym archiwum możesz szukać po MAC lub interfejsie. **Podsumowanie CSV** podaje liczniki według dni UTC. Pomija IP, MAC, interfejsy i etykiety. **Wyczyść archiwum** usuwa zapisane obserwacje. Ustawienie retencji na **Wyłączone** usuwa dane i zatrzymuje zbieranie.

## Nazwy hostów

**Sprawdź plik hosts** odczytuje nazwy przypisane lokalnie do adresów IPv4 i IPv6 wybranego urządzenia. Wynik pokazuje plik i czas odczytu. Ta funkcja nie wysyła zapytania DNS.

## Weryfikacja

- 46 testów frontendu i build produkcyjny. Test przeglądarkowy w 820 i 1280 px objął zgodę, oś czasu, wyszukiwanie, CSV, kasowanie, wyłączenie i odczyt nazw IPv4 oraz IPv6.
- 9 wyizolowanych testów Rust objęło SQLite, deduplikację, retencję, limit wpisów oraz parsery. Sprawdziłem też ponowne otwarcie bazy zapisanej na dysku i czyszczenie po wyłączeniu. Pełny lokalny build wymaga bibliotek GTK i GLib.
- Kontrolowana próba 16 odczytów po 1024 wpisy potwierdziła limit 12 000 rekordów godzinowych oraz działanie wyszukiwania i eksportu przy pełnym archiwum.
- [Windows i Linux CI](https://github.com/foidslayer1337/aegis/actions/runs/50623224753) oraz [pakowanie](https://github.com/foidslayer1337/aegis/actions/runs/50625016901) sprawdziły źródło, start aplikacji i paczki. Wydanie zawiera instalator i wersję portable Windows, RPM, AppImage oraz `SHA256SUMS.txt`.

[Stan roadmapy](../PROJECT_STATUS.md)
