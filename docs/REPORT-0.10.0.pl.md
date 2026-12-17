# AEGIS 0.10.0 · Porównanie okresów

[Wydanie](https://github.com/foidslayer1337/aegis/releases/tag/v0.10.0) · [Kod](https://github.com/foidslayer1337/aegis/tree/c6a05a9c2c427796785148f454ff73d6d1adff67) · [Testy](https://github.com/foidslayer1337/aegis/actions/runs/50053372808) · [Publikacja](https://github.com/foidslayer1337/aegis/actions/runs/50055958852)

## Zmiany

- W **Raporty → Porównaj z poprzednim** wybierz dzień, 7 albo 30 dni. Dostaniesz zestawienie z poprzednim, sąsiadującym okresem o tej samej liczbie lokalnych dni.
- Tabela pokazuje RX, TX, transfer na godzinę obserwacji, średni CPU, RAM i GPU oraz najwyższy zaobserwowany odczyt liczby połączeń TCP. Obok dat widać liczby próbek i czas pomiaru transferu. Różnice obciążenia są w punktach procentowych.
- **CSV obu okresów** zapisuje statystyki obu zakresów w jednym pliku z kolumną `window`. Zwykły przycisk eksportu nadal zapisuje wybrany okres w PDF, CSV albo JSON. Porównanie korzysta tylko z agregatów SQLite.

## Weryfikacja

Testy obejmują zmianę roku, zmianę czasu wiosną i jesienią, zgodność granic, brak starszych danych oraz różnicę między brakiem odczytu a zmierzoną wartością 0. Rust sprawdza poprawność dwóch okien, odczyt z SQLite i połączony CSV. Scenariusz Chromium wykorzystuje kontrolowaną odpowiedź do sprawdzenia różnic surowych, różnic po przeliczeniu na czas obserwacji, braku próbek, eksportu i dopasowania panelu do węższego okna. Próby startu i instalacji uruchamiają przygotowane paczki.

## Ograniczenia

Wyniki opisują zapisane obserwacje. Różna długość monitoringu, pauza i zmiana czasu mogą wpływać na łączny transfer. Obróbka danych nie uzupełnia luk. Dwa zakresy po 30 dni przekraczają maksymalną retencję 30 dni, dlatego nie mogą mieć jednocześnie pełnego pokrycia. CSV nie obejmuje IP, procesów ani dziennika zdarzeń. Test fizycznej instalacji na Fedorze KDE Wayland pozostaje otwarty.

## Rozruch paczek i próby ECO

- Testy · Ubuntu, Xvfb · SOAK: 236.2 seconds, 48 desktop samples, RSS change +17.3 MiB · INSTALL: RPM payload metadata, unpack and native startup, 48 Eco observations · INSTALL: AppImage extraction and AppRun startup
- Testy · Windows · SOAK: 237.9 seconds, 48 desktop samples, RSS change -146.0 MiB · INSTALL: NSIS per-user install and native startup, 48 Eco observations
- Publikacja · Windows · SOAK: 237.8 seconds, 48 desktop samples, RSS change -133.3 MiB · INSTALL: NSIS per-user install and native startup, 48 Eco observations
- Publikacja · Ubuntu, Xvfb · SOAK: 237.1 seconds, 48 desktop samples, RSS change +24.2 MiB · INSTALL: RPM payload metadata, unpack and native startup, 48 Eco observations · INSTALL: AppImage extraction and AppRun startup

## Wyniki testów

| Przebieg | TypeScript | Rust |
| --- | ---: | ---: |
| Testy · Ubuntu, Xvfb | 39 | 32 |
| Testy · Windows | 39 | 28 |
| Publikacja · Windows | 39 | 28 |
| Publikacja · Ubuntu, Xvfb | 39 | 32 |

Wszystkie powyższe testy przeszły. Liczby dla Windows i Linuksa obejmują część wspólną. Oba systemy przeszły też test uruchomienia wersji desktopowej.

## Pomiary całej aplikacji

| Przebieg | Tryb | Próbki | Średnie CPU | Średnie USS (MiB) | Średnie RSS (MiB) | Maks. RSS (MiB) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Testy · Ubuntu, Xvfb | Zwykły | 20 | 3,02% | 274,1 | 521,0 | 525,3 |
| Testy · Ubuntu, Xvfb | ECO | 24 | 0,95% | 243,3 | 487,0 | 491,8 |
| Testy · Windows | Zwykły | 22 | 1,01% | 155,8 | 351,5 | 362,7 |
| Testy · Windows | ECO | 24 | 0,48% | 154,7 | 349,6 | 359,5 |
| Publikacja · Windows | Zwykły | 22 | 0,49% | 154,3 | 349,2 | 360,8 |
| Publikacja · Windows | ECO | 24 | 0,45% | 153,7 | 349,1 | 356,3 |
| Publikacja · Ubuntu, Xvfb | Zwykły | 19 | 2,57% | 267,2 | 517,1 | 519,5 |
| Publikacja · Ubuntu, Xvfb | ECO | 24 | 0,88% | 242,8 | 492,2 | 494,7 |

Pomiary obejmują aktywny panel i dostępne procesy potomne na maszynach wirtualnych GitHuba, po rozgrzaniu. USS opisuje pamięć prywatną. RSS może liczyć te same strony współdzielone wielokrotnie. To krótkie przebiegi. Nie potwierdzają osiągnięcia celu 150 MB RAM ani wpływu aplikacji na FPS. Potrzebne są dłuższe pomiary na Windows 11 i Fedorze KDE Wayland.

## Pobieranie po zalogowaniu do GitHuba

| Plik | Rozmiar w bajtach |
| --- | ---: |
| [AEGIS-0.10.0-linux-x86_64.AppImage](https://github.com/foidslayer1337/aegis/releases/download/v0.10.0/AEGIS-0.10.0-linux-x86_64.AppImage) | 85 989 880 |
| [AEGIS-0.10.0-linux-x86_64.rpm](https://github.com/foidslayer1337/aegis/releases/download/v0.10.0/AEGIS-0.10.0-linux-x86_64.rpm) | 9 359 310 |
| [AEGIS-0.10.0-windows-x64-portable.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.10.0/AEGIS-0.10.0-windows-x64-portable.exe) | 28 893 184 |
| [AEGIS-0.10.0-windows-x64-setup.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.10.0/AEGIS-0.10.0-windows-x64-setup.exe) | 5 293 842 |
| [SHA256SUMS.txt](https://github.com/foidslayer1337/aegis/releases/download/v0.10.0/SHA256SUMS.txt) | 402 |

Zweryfikowano tag i SHA-256 paczek oraz pliku kontrolnego. Repozytorium pozostaje prywatne. Zachowano poprzednie wydania. Jednorazową konfigurację publikacji usunięto z gałęzi głównej. Pliki nie mają podpisu wydawcy. Pełny test instalacji i aktualizacji na docelowych komputerach pozostaje do wykonania.
