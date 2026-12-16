# AEGIS 0.4.0 · Alerty i wydajność

[Wydanie](https://github.com/foidslayer1337/aegis/releases/tag/v0.4.0) · [Kod](https://github.com/foidslayer1337/aegis/tree/52f39e69d5f0766db768b6c35dd7c06c17cbe52b) · [Testy](https://github.com/foidslayer1337/aegis/actions/runs/49876711898) · [Publikacja](https://github.com/foidslayer1337/aegis/actions/runs/49878129806)

## Nowe funkcje

- **Zdarzenia → Ustaw alerty** otwiera ustawienia komunikatów i progów. Systemowe powiadomienia wymagają włączenia. Możesz zaznaczyć kategorie, pominąć zaufane urządzenia, wyciszyć godzinę lub wybrać godziny ciszy. Gdy początek i koniec są takie same, cisza obowiązuje całą dobę.
- **Wyślij test** prosi system o wyświetlenie krótkiego komunikatu również podczas ciszy. AEGIS przekazuje tylko stałą treść w wybranym języku. Automatyczne komunikaty są ograniczone do jednego na minutę. Nie ma kolejki do ponownego odtwarzania po wyciszeniu.
- Przekroczenia wybranego obciążenia CPU, pamięci, pobierania lub wysyłania trafiają do dziennika po trzech kolejnych pomiarach. Warunek odblokowuje się po spadku poniżej 90% progu. Brak próbki, zmiana wartości progu, wznowienie lub przerwa ponad 30 sekund rozpoczynają liczenie od nowa. Domyślnie wszystkie cztery progi są wyłączone.
- W dzienniku można znaleźć urządzenie po nazwie, adres lub PID. Wpisy zawierają źródło zmiany, dowody i podpowiedzi. Filtr **Do sprawdzenia** wyróżnia zmiany trasy, nasłuchy i przekroczenia progów. Zmiana sama w sobie nie jest dowodem ataku.
- Przegląd pokazuje stan ostatniej ręcznej kontroli i ostatnie zdarzenie. Flaga `--eco` przy uruchomieniu włącza oszczędzanie na jedną sesję.

## Weryfikacja funkcji

- Testy obejmują warunek trzech pomiarów, ponowne uzbrojenie, konwersję MiB/s, przerwy, ciszę przechodzącą przez północ, ręczne wyciszenie, limity częstotliwości, filtrowanie kategorii i etykiet zaufania.
- Windows sprawdza kodowanie i ograniczanie tekstu. Linux sprawdza typ i zawartość komunikatu D-Bus. Testy nie wyświetlają alertów na pulpicie użytkownika. Przyjęcie żądania przez system nie gwarantuje wyświetlenia komunikatu. Tryb skupienia i ustawienia pulpitu mogą go ukryć.
- Chromium otwiera dziesięć ekranów na danych maszyny testowej. Sprawdza też ustawienia powiadomień, zmianę limitu CPU, nawigację z dziennika i wywołanie testu przez podstawiony kanał aplikacji.
- Zmieniono pomiar startu, żeby oprócz zwykłego okna sprawdzać drugi start na tej samej maszynie z argumentem `--eco`. W obu przebiegach test wymaga rzeczywistych danych i działania menu zasobnika przez natywne API.

## Ograniczenia i kolejne prace

Komunikaty Windows wykorzystują tymczasową ikonę w obszarze powiadomień, a Linux wymaga usługi powiadomień w sesji użytkownika. Rzeczywiste wyświetlanie i interakcja z menu w środowisku użytkownika pozostają do sprawdzenia. Krótsze skoki między próbkami mogą umknąć. VPN może wpływać na łączny transfer. Przy wyłączonym programie pomiary i powiadomienia ustają. Kolejny etap obejmuje historię transferu z liczników i raporty z zakresów czasu.

## Wyniki testów

| Przebieg | TypeScript | Rust |
| --- | ---: | ---: |
| Testy · Windows | 23 | 13 |
| Testy · Ubuntu, Xvfb | 23 | 16 |
| Publikacja · Windows | 23 | 13 |
| Publikacja · Ubuntu, Xvfb | 23 | 16 |

Wszystkie powyższe testy przeszły. Liczby dla Windows i Linuksa obejmują część wspólną. Oba systemy przeszły też test uruchomienia wersji desktopowej.

## Pomiary całej aplikacji

| Przebieg | Tryb | Próbki | Średnie CPU | Średnie USS (MiB) | Średnie RSS (MiB) | Maks. RSS (MiB) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Testy · Windows | Zwykły | 22 | 0,74% | 155,3 | 348,0 | 357,7 |
| Testy · Windows | ECO | 24 | 0,26% | 154,2 | 344,9 | 351,8 |
| Testy · Ubuntu, Xvfb | Zwykły | 19 | 8,27% | 304,4 | 549,9 | 552,8 |
| Testy · Ubuntu, Xvfb | ECO | 24 | 2,80% | 263,8 | 509,2 | 512,5 |
| Publikacja · Windows | Zwykły | 23 | 0,74% | 156,0 | 350,3 | 360,3 |
| Publikacja · Windows | ECO | 24 | 0,38% | 154,2 | 345,1 | 352,0 |
| Publikacja · Ubuntu, Xvfb | Zwykły | 20 | 8,81% | 295,0 | 541,2 | 543,0 |
| Publikacja · Ubuntu, Xvfb | ECO | 24 | 3,03% | 263,1 | 510,8 | 512,5 |

Pomiary obejmują aktywny panel i dostępne procesy potomne na maszynach wirtualnych GitHuba, po rozgrzaniu. USS opisuje pamięć prywatną. RSS może liczyć te same strony współdzielone wielokrotnie. To krótkie przebiegi. Nie potwierdzają osiągnięcia celu 150 MB RAM ani wpływu aplikacji na FPS. Potrzebne są dłuższe pomiary na Windows 11 i Fedorze KDE Wayland.

## Pobieranie po zalogowaniu do GitHuba

| Plik | Rozmiar w bajtach |
| --- | ---: |
| [AEGIS-0.4.0-linux-x86_64.AppImage](https://github.com/foidslayer1337/aegis/releases/download/v0.4.0/AEGIS-0.4.0-linux-x86_64.AppImage) | 82 471 416 |
| [AEGIS-0.4.0-linux-x86_64.rpm](https://github.com/foidslayer1337/aegis/releases/download/v0.4.0/AEGIS-0.4.0-linux-x86_64.rpm) | 4 054 163 |
| [AEGIS-0.4.0-windows-x64-portable.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.4.0/AEGIS-0.4.0-windows-x64-portable.exe) | 11 366 912 |
| [AEGIS-0.4.0-windows-x64-setup.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.4.0/AEGIS-0.4.0-windows-x64-setup.exe) | 2 949 476 |
| [SHA256SUMS.txt](https://github.com/foidslayer1337/aegis/releases/download/v0.4.0/SHA256SUMS.txt) | 398 |

Zweryfikowano tag i SHA-256 paczek oraz pliku kontrolnego. Repozytorium pozostaje prywatne. Zachowano poprzednie wydania. Jednorazową konfigurację publikacji usunięto z gałęzi głównej. Pliki nie mają podpisu wydawcy. Pełny test instalacji i aktualizacji na docelowych komputerach pozostaje do wykonania.
