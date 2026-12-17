# AEGIS 0.8.0 · Praca z klawiaturą i testy paczek

[Wydanie](https://github.com/foidslayer1337/aegis/releases/tag/v0.8.0) · [Kod](https://github.com/foidslayer1337/aegis/tree/98132e9300911a9ca3968f1b553544b2dd3362a2) · [Testy](https://github.com/foidslayer1337/aegis/actions/runs/49997729360) · [Publikacja](https://github.com/foidslayer1337/aegis/actions/runs/49999907595)

## Zmiany

- **Ctrl+K** otwiera paletę widoków, urządzeń, procesów i akcji. Strzałki wybierają wynik, Enter otwiera, Esc zamyka. Paleta rozpoznaje aliasy takie jak `tcp`, `dns`, `rx` i `audit`. Polskie nazwy widoków można wpisywać bez znaków diakrytycznych. Skrót **/** przechodzi do filtra, gdy bieżący ekran go udostępnia.
- Dolny pasek pokazuje stan próbkowania, poprzedni czas odczytu i prędkości RX/TX na bazie ostatniej próbki. W historii nadal opisuje bieżący monitoring. Etykiety i układ nie wymagają sieciowych fontów.
- Przełącznik **Widok kompaktowy** zapamiętuje gęstość na tym urządzeniu. W tabelach procesów i gniazd nagłówki są widoczne podczas przewijania. PID, adresy i odczyty są wyrównane typografią monospace.

- W ECO lista procesów i gniazd odświeża się razem po co najmniej 14 sekundach. Zwykłe liczniki systemu i kart są próbkowane według ustawionej częstotliwości. Widoki systemu, połączeń, mapy i szczegółów minuty pokazują czas odczytu listy.
- Audyt odczytuje stan Secure Boot. Windows używa udokumentowanej wartości stanu w rejestrze, Linux czyta zmienną UEFI. Niedostępny odczyt pozostaje nieznany.
- Ustawienia zawierają pomoc o skrótach, transferze, mapie, audycie i pobieraniu wersji.

## Instalacja i dłuższe pomiary

Test przeglądarkowy przechodzi przez wyszukiwanie aliasów, strzałki, Enter, Esc, fokus filtra i zapis gęstości. Test na Windows uruchamia instalację NSIS dla bieżącego użytkownika na maszynie GitHuba. Na Linuksie test odczytuje metadane RPM, rozpakowuje paczkę i uruchamia wskazany plik. Na obrazie Ubuntu 22.04 narzędzie rpm2cpio zwracało błąd mimo dostępnych metadanych. Test rozpakowuje paczkę programem bsdtar i wymaga poprawnego uruchomienia pliku z paczki. Test AppImage uruchamia program przez rozpakowany AppRun. Na dwóch systemach dłuższy przebieg ECO czeka na 48 pomiarów w żywym oknie i mierzy użycie pamięci całego drzewa procesów.

## Ograniczenia

W trybie ECO krótkie procesy i połączenia mogą nie trafić na listę. Maszyna testowa nie zastępuje Fedory na Waylandzie i Windowsa z docelowym sprzętem. Do oceny wpływu na FPS potrzebne są pomiary z uruchomioną grą. Pliki wydania pozostają testowe i bez podpisu wydawcy.

## Kolejny etap

Sprawdzenie companion na Androidzie, instalacja bez FUSE na docelowych systemach, podpisy dystrybucyjne i decyzja o mechanizmie aktualizacji.

## Rozruch paczek i próby ECO

- Testy · Windows · SOAK: 237.1 seconds, 48 desktop samples, RSS change -122.5 MiB · INSTALL: NSIS per-user install and native startup, 48 Eco observations
- Testy · Ubuntu, Xvfb · SOAK: 236.5 seconds, 48 desktop samples, RSS change +14.0 MiB · INSTALL: RPM payload metadata, unpack and native startup, 48 Eco observations · INSTALL: AppImage extraction and AppRun startup
- Publikacja · Windows · SOAK: 237.6 seconds, 48 desktop samples, RSS change -151.3 MiB · INSTALL: NSIS per-user install and native startup, 48 Eco observations
- Publikacja · Ubuntu, Xvfb · SOAK: 236.0 seconds, 48 desktop samples, RSS change +11.2 MiB · INSTALL: RPM payload metadata, unpack and native startup, 48 Eco observations · INSTALL: AppImage extraction and AppRun startup

## Wyniki testów

| Przebieg | TypeScript | Rust |
| --- | ---: | ---: |
| Testy · Windows | 34 | 26 |
| Testy · Ubuntu, Xvfb | 34 | 30 |
| Publikacja · Windows | 34 | 26 |
| Publikacja · Ubuntu, Xvfb | 34 | 30 |

Wszystkie powyższe testy przeszły. Liczby dla Windows i Linuksa obejmują część wspólną. Oba systemy przeszły też test uruchomienia wersji desktopowej.

## Pomiary całej aplikacji

| Przebieg | Tryb | Próbki | Średnie CPU | Średnie USS (MiB) | Średnie RSS (MiB) | Maks. RSS (MiB) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Testy · Windows | Zwykły | 22 | 0,80% | 155,8 | 352,4 | 362,9 |
| Testy · Windows | ECO | 24 | 0,26% | 153,4 | 351,1 | 358,2 |
| Testy · Ubuntu, Xvfb | Zwykły | 20 | 3,21% | 273,6 | 519,8 | 529,9 |
| Testy · Ubuntu, Xvfb | ECO | 24 | 1,05% | 241,4 | 489,2 | 493,6 |
| Publikacja · Windows | Zwykły | 23 | 0,70% | 155,1 | 354,1 | 365,5 |
| Publikacja · Windows | ECO | 27 | 0,34% | 153,7 | 349,7 | 357,9 |
| Publikacja · Ubuntu, Xvfb | Zwykły | 19 | 2,09% | 267,5 | 512,4 | 516,1 |
| Publikacja · Ubuntu, Xvfb | ECO | 24 | 0,68% | 247,5 | 496,8 | 503,1 |

Pomiary obejmują aktywny panel i dostępne procesy potomne na maszynach wirtualnych GitHuba, po rozgrzaniu. USS opisuje pamięć prywatną. RSS może liczyć te same strony współdzielone wielokrotnie. To krótkie przebiegi. Nie potwierdzają osiągnięcia celu 150 MB RAM ani wpływu aplikacji na FPS. Potrzebne są dłuższe pomiary na Windows 11 i Fedorze KDE Wayland.

## Pobieranie po zalogowaniu do GitHuba

| Plik | Rozmiar w bajtach |
| --- | ---: |
| [AEGIS-0.8.0-linux-x86_64.AppImage](https://github.com/foidslayer1337/aegis/releases/download/v0.8.0/AEGIS-0.8.0-linux-x86_64.AppImage) | 85 944 824 |
| [AEGIS-0.8.0-linux-x86_64.rpm](https://github.com/foidslayer1337/aegis/releases/download/v0.8.0/AEGIS-0.8.0-linux-x86_64.rpm) | 9 287 968 |
| [AEGIS-0.8.0-windows-x64-portable.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.8.0/AEGIS-0.8.0-windows-x64-portable.exe) | 28 716 032 |
| [AEGIS-0.8.0-windows-x64-setup.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.8.0/AEGIS-0.8.0-windows-x64-setup.exe) | 5 246 046 |
| [SHA256SUMS.txt](https://github.com/foidslayer1337/aegis/releases/download/v0.8.0/SHA256SUMS.txt) | 398 |

Zweryfikowano tag i SHA-256 paczek oraz pliku kontrolnego. Repozytorium pozostaje prywatne. Zachowano poprzednie wydania. Jednorazową konfigurację publikacji usunięto z gałęzi głównej. Pliki nie mają podpisu wydawcy. Pełny test instalacji i aktualizacji na docelowych komputerach pozostaje do wykonania.
