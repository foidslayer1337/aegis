# AEGIS 0.9.0 · Archiwum zdarzeń

[Wydanie](https://github.com/foidslayer1337/aegis/releases/tag/v0.9.0) · [Kod](https://github.com/foidslayer1337/aegis/tree/0dc34a17919bbc41215a1cf1e470a017663bb63d) · [Testy](https://github.com/foidslayer1337/aegis/actions/runs/50007520701) · [Publikacja](https://github.com/foidslayer1337/aegis/actions/runs/50009825296)

## Zmiany

- W **Zdarzenia → Archiwum** można włączyć lokalny zapis liczników zdarzeń. Wybierz wcześniej retencję historii. Zapis działa od chwili potwierdzenia. Dotychczasowy dziennik jednej sesji pozostaje dostępny.
- Wybór daty, kategoria i filtr **Do sprawdzenia** ułatwiają przejrzenie wcześniejszych okresów. Kliknięcie minuty otwiera próbki z odpowiadającej jej godziny. **Historia** pokazuje pomiary i archiwum dla tego samego dnia lub godziny.
- CSV zapisuje całe archiwum wybranego dnia do katalogu pobierania. Każdy wiersz ma czas początku minuty, kategorię i licznik.
- Archiwum zapisuje liczniki, kategorię i czas. Nazwy procesów, IP, MAC, PID i etykiety pozostają w oddzielnych widokach. Wyłączenie archiwum usuwa jego wpisy i pozostawia pomiary. Wyłączenie historii usuwa również archiwum. Komunikat o nieudanym zapisie informuje o możliwej luce.

- **Ochrona** porównuje dwa ostatnie odczyty audytu z tej sesji. Zmiana odczytanej wartości, utrata odczytu i zmiana źródła lub kryterium mają osobne oznaczenia.

## Weryfikacja

Testy SQLite obejmują brak zgody, brak zapisu sprzed zgody, powtórzenie tej samej próbki, eksport, ponowne otwarcie bazy, retencję i wyczyszczenie tabeli. Testy TypeScript sprawdzają osiem kategorii, filtrowanie i porównanie audytu. Chromium sprawdza potwierdzenie, datę, filtr, CSV, przejście do właściwej godziny usunięcie archiwum i przejście wyniku audytu do stanu „Brak odczytu”. Scenariusz ekranu używa kontrolowanych danych mostu. Rozruch i próby instalacyjne uruchamiają binarne wydania aplikacji.

### Poprawki podczas weryfikacji

Usunięto konflikt nazw plików modułu z panelem archiwum na Windowsie. Scenariusz porównania audytu wykonuje teraz jawny odczyt początkowy przed symulacją utraty danych, aby sprawdzał rzeczywiste przejście między dwoma wynikami.

## Ograniczenia

Licznik odzwierciedla obserwacje aplikacji, a krótkie zdarzenia między próbkami mogą umknąć. Brak zapisu może też oznaczać wyłączony program lub pauzę. Obowiązuje retencja 1, 7 lub 30 dni. Archiwum i eksporty pozostają lokalne. Zapisane pliki CSV trzeba usunąć osobno. Po powrocie do starszej wersji jej kod nie oczyszcza tabeli archiwum. Test fizycznej instalacji na Fedorze KDE Wayland pozostaje otwarty.

## Rozruch paczek i próby ECO

- Testy · Windows · SOAK: 237.3 seconds, 48 desktop samples, RSS change -129.6 MiB · INSTALL: NSIS per-user install and native startup, 48 Eco observations
- Testy · Ubuntu, Xvfb · SOAK: 236.9 seconds, 48 desktop samples, RSS change +17.0 MiB · INSTALL: RPM payload metadata, unpack and native startup, 48 Eco observations · INSTALL: AppImage extraction and AppRun startup
- Publikacja · Ubuntu, Xvfb · SOAK: 236.9 seconds, 48 desktop samples, RSS change +21.7 MiB · INSTALL: RPM payload metadata, unpack and native startup, 48 Eco observations · INSTALL: AppImage extraction and AppRun startup
- Publikacja · Windows · SOAK: 236.8 seconds, 48 desktop samples, RSS change -161.0 MiB · INSTALL: NSIS per-user install and native startup, 48 Eco observations

## Wyniki testów

| Przebieg | TypeScript | Rust |
| --- | ---: | ---: |
| Testy · Windows | 37 | 28 |
| Testy · Ubuntu, Xvfb | 37 | 32 |
| Publikacja · Ubuntu, Xvfb | 37 | 32 |
| Publikacja · Windows | 37 | 28 |

Wszystkie powyższe testy przeszły. Liczby dla Windows i Linuksa obejmują część wspólną. Oba systemy przeszły też test uruchomienia wersji desktopowej.

## Pomiary całej aplikacji

| Przebieg | Tryb | Próbki | Średnie CPU | Średnie USS (MiB) | Średnie RSS (MiB) | Maks. RSS (MiB) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Testy · Windows | Zwykły | 24 | 0,74% | 155,8 | 352,6 | 363,4 |
| Testy · Windows | ECO | 24 | 0,29% | 153,1 | 348,0 | 354,7 |
| Testy · Ubuntu, Xvfb | Zwykły | 20 | 3,49% | 270,0 | 516,5 | 522,1 |
| Testy · Ubuntu, Xvfb | ECO | 24 | 1,00% | 243,3 | 491,1 | 494,7 |
| Publikacja · Ubuntu, Xvfb | Zwykły | 20 | 3,54% | 264,8 | 513,1 | 516,6 |
| Publikacja · Ubuntu, Xvfb | ECO | 24 | 1,15% | 242,4 | 490,3 | 497,3 |
| Publikacja · Windows | Zwykły | 25 | 0,80% | 156,4 | 356,2 | 366,9 |
| Publikacja · Windows | ECO | 24 | 0,55% | 153,0 | 348,3 | 354,9 |

Pomiary obejmują aktywny panel i dostępne procesy potomne na maszynach wirtualnych GitHuba, po rozgrzaniu. USS opisuje pamięć prywatną. RSS może liczyć te same strony współdzielone wielokrotnie. To krótkie przebiegi. Nie potwierdzają osiągnięcia celu 150 MB RAM ani wpływu aplikacji na FPS. Potrzebne są dłuższe pomiary na Windows 11 i Fedorze KDE Wayland.

## Pobieranie po zalogowaniu do GitHuba

| Plik | Rozmiar w bajtach |
| --- | ---: |
| [AEGIS-0.9.0-linux-x86_64.AppImage](https://github.com/foidslayer1337/aegis/releases/download/v0.9.0/AEGIS-0.9.0-linux-x86_64.AppImage) | 85 948 920 |
| [AEGIS-0.9.0-linux-x86_64.rpm](https://github.com/foidslayer1337/aegis/releases/download/v0.9.0/AEGIS-0.9.0-linux-x86_64.rpm) | 9 332 270 |
| [AEGIS-0.9.0-windows-x64-portable.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.9.0/AEGIS-0.9.0-windows-x64-portable.exe) | 28 714 496 |
| [AEGIS-0.9.0-windows-x64-setup.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.9.0/AEGIS-0.9.0-windows-x64-setup.exe) | 5 255 440 |
| [SHA256SUMS.txt](https://github.com/foidslayer1337/aegis/releases/download/v0.9.0/SHA256SUMS.txt) | 398 |

Zweryfikowano tag i SHA-256 paczek oraz pliku kontrolnego. Repozytorium pozostaje prywatne. Zachowano poprzednie wydania. Jednorazową konfigurację publikacji usunięto z gałęzi głównej. Pliki nie mają podpisu wydawcy. Pełny test instalacji i aktualizacji na docelowych komputerach pozostaje do wykonania.
