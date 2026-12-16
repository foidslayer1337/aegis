# AEGIS 0.3.0 · Ochrona i diagnostyka DNS

[Wydanie](https://github.com/foidslayer1337/aegis/releases/tag/v0.3.0) · [Przetestowany kod](https://github.com/foidslayer1337/aegis/tree/4a989fdeb724e5c1af958d69a8d4df362b6e668c) · [Testy](https://github.com/foidslayer1337/aegis/actions/runs/49872714111) · [Publikacja](https://github.com/foidslayer1337/aegis/actions/runs/49873926638)

## Co się zmieniło

- **Ochrona → Sprawdź teraz** wykonuje pięć kontroli na żądanie. Na Windowsie są to uprawnienia procesu, trzy profile zapory i ochrona w czasie rzeczywistym aktywnego Defendera. W Linuksie sprawdzane są uprawnienia procesu, ASLR, dwie formy ochrony dowiązań i tryb SELinux. Każdy wiersz wskazuje źródło. Przy rozbieżności pojawia się wskazówka.
- **Diagnostyka → Odczytaj DNS** pokazuje adresy skonfigurowanych serwerów. Kolejny pełny odczyt pozwala sprawdzić, co się zmieniło. Porównanie pomija kolejność i rozróżnia interfejsy lub źródła. Po odczycie częściowym potrzebne są dwa pełne odczyty.
- **Zdarzenia** grupują identyczne wpisy występujące w odstępach krótszych niż minuta i pokazują liczbę wystąpień. Zmiana procesu, adresu lub rodzaju zdarzenia tworzy osobny wpis.
- **Ustawienia → Tryb oszczędny** wyłącza miniwykresy i animacje. Główny wykres pozostaje dostępny. Minimalny odstęp pomiarów wynosi 5 sekund. Ustawienie 10 sekund pozostaje bez zmian.
- **Ustawienia → Ikona w zasobniku** włącza menu z powrotem do okna i zakończeniem pracy. Windows pozwala ukryć okno, a Linux zminimalizować je z zachowaniem możliwości powrotu przez pasek zadań. Przycisk zamknięcia nadal kończy pracę programu. Autostart pozostaje wyłączony.

## Granice odczytów

Wynik jest liczbą spełnionych kryteriów spośród pięciu. Liczba zweryfikowanych pozycji pokazuje, ile wyników udało się potwierdzić. Brak danych nie jest błędem konfiguracji i nie zwiększa wyniku. Na obu platformach kryteria są różne. Panel nie ocenia całego komputera ani skuteczności wszystkich reguł zapory. [Lista źródeł i kryteriów](checks.md)

Odczyt DNS nie wysyła zapytań i nie rejestruje odwiedzanych domen. Wyniki nie potwierdzają działania serwera ani szyfrowania. Przeglądarka, VPN lub lokalny pośrednik mogą korzystać z innych ustawień. Wyniki ręcznych odczytów pozostają w pamięci. Można je usunąć ikoną kosza. Do SQLite i CSV nie trafiają adresy DNS ani wyniki kontroli ochrony.

## Testy

Każda platforma zaliczyła 18 testów TypeScript. Na Windowsie przeszło 11 testów Rust, a na Ubuntu 22.04 przeszło 14. Część testów jest wspólna dla obu systemów. Wyniki potwierdzono ponownie przy budowie plików do wydania. W pierwszym przebiegu Windows udostępnił wyniki 5 z 5 kontroli, Ubuntu 4 z 5. Te liczby opisują dostępność danych na maszynach CI.

- Sprawdzono rzeczywiste odczyty z obu systemów, w tym dostępność źródeł kontroli oraz poprawność postaci adresów. Dane testowe z hosta pozostały na maszynach CI. Do wydania nie dołączono ustawień ani adresów.
- Test w Chromium sprawdził dziesięć widoków przy szerokościach 820 i 1280 px, brak samoczynnych odczytów DNS i ochrony, odświeżanie i usuwanie wyników, wyszukiwanie, język, ustawienia zasobnika i ECO.
- Próba natywna uruchomiła aplikację, odebrała 16 próbek, po czym utworzyła ikonę zasobnika, zmieniła język menu i ukryła ikonę. Test API nie potwierdza obsługi kliknięć w rzeczywistej powłoce pulpitu.
- W osobnej lokalnej próbie harmonogramu użyto wirtualnego zegara i symulacji odpowiedzi bez opóźnień. W przedziale od 0 do 60 sekund bez końcowej granicy przy nastawie 2 s wykonano 30 odczytów zwykłych, 12 w ECO oraz 3 przy ukryciu po pierwszym odczycie. Po przywróceniu okna nastąpił odczyt bez czekania na kolejny interwał. To pomiar liczby wywołań, bez oszacowania oszczędności energii.

## Aktywne okno w zwykłym trybie

| Przebieg | Próbki okna | CPU okna | USS (MiB) | RSS (MiB) | Szczyt RSS (MiB) | CPU modułu odczytu | Szczyt RSS modułu (MiB) | Próbka z JSON (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Testy · Windows | 21 | 0,48% | 155,1 | 347,9 | 359,4 | 0,119% | 18,92 | 6,75 |
| Testy · Ubuntu, Xvfb | 19 | 7,13% | 295,7 | 541,1 | 544,1 | 0,398% | 3,11 | 17,23 |
| Publikacja · Windows | 22 | 0,70% | 155,1 | 348,0 | 358,2 | 0,157% | 19,03 | 6,66 |
| Publikacja · Ubuntu, Xvfb | 20 | 8,12% | 294,1 | 540,3 | 545,4 | 0,471% | 3,11 | 19,34 |

Wyniki to krótkie pomiary na maszynach wirtualnych GitHuba z włączonym przeglądem i domyślnym interwałem. CPU obejmuje widoczne procesy potomne i uwzględnia liczbę procesorów logicznych. USS sumuje strony unikatowe dla procesów. RSS może wielokrotnie uwzględniać strony współdzielone. Cel 150 MB dla całej aplikacji pozostaje nieosiągnięty. Linux w Xvfb nadal wymaga pomiaru na sprzętowym pulpicie. Brakuje długiego porównania CPU i RAM w ECO oraz podczas gry.

## Pliki po zalogowaniu do GitHuba

| Plik | Rozmiar w bajtach |
| --- | ---: |
| [AEGIS-0.3.0-linux-x86_64.AppImage](https://github.com/foidslayer1337/aegis/releases/download/v0.3.0/AEGIS-0.3.0-linux-x86_64.AppImage) | 82 442 744 |
| [AEGIS-0.3.0-linux-x86_64.rpm](https://github.com/foidslayer1337/aegis/releases/download/v0.3.0/AEGIS-0.3.0-linux-x86_64.rpm) | 4 031 033 |
| [AEGIS-0.3.0-windows-x64-portable.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.3.0/AEGIS-0.3.0-windows-x64-portable.exe) | 11 396 608 |
| [AEGIS-0.3.0-windows-x64-setup.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.3.0/AEGIS-0.3.0-windows-x64-setup.exe) | 2 946 475 |
| [SHA256SUMS.txt](https://github.com/foidslayer1337/aegis/releases/download/v0.3.0/SHA256SUMS.txt) | 398 |

Zweryfikowano tag i sumy SHA-256 wszystkich paczek oraz pliku kontrolnego. Repozytorium pozostaje prywatne. Zachowano [0.1.0](https://github.com/foidslayer1337/aegis/releases/tag/v0.1.0) i [0.2.0](https://github.com/foidslayer1337/aegis/releases/tag/v0.2.0). Jednorazową konfigurację publikacji usunięto z gałęzi głównej. Zasady kolejnych wydań znajdują się w [dokumentacji projektu](releases.md).

## Kolejne prace

1. Zweryfikować instalację, aktualizację, działanie zasobnika i powrót z uśpienia na Windows 11 oraz Fedorze KDE Wayland. Wersja testowa nie ma podpisu wydawcy.
2. Zmierzyć rzeczywistą pamięć i CPU przy dłuższej pracy w tle oraz wpływ na FPS. Ograniczyć zużycie pamięci i koszt renderowania na Linuksie.
3. Dodać opcjonalne powiadomienia systemowe i filtrowanie kategorii alertów. Program nie zmienia reguł zapory ani ustawień DNS.
