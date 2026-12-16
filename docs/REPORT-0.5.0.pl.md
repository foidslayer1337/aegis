# AEGIS 0.5.0 · Raporty i historia minuty

[Wydanie](https://github.com/foidslayer1337/aegis/releases/tag/v0.5.0) · [Kod](https://github.com/foidslayer1337/aegis/tree/766c7d814a18a8c02aeb02546511f70ebd54861d) · [Testy](https://github.com/foidslayer1337/aegis/actions/runs/49880283516) · [Publikacja](https://github.com/foidslayer1337/aegis/actions/runs/49881956445)

## Co jest dostępne

- W **Raportach** wybierasz końcową datę i zakres obejmujący 1, 7 albo 30 dni kalendarzowych. Dla jednego dnia wykres pokazuje godziny. Po wybraniu słupka możesz przejść do odpowiedniego miejsca w historii.
- Aplikacja sumuje zmiany liczników kart podczas obserwacji. Pokazuje czas pokryty pomiarami, transfer w obu kierunkach, obciążenie i liczbę połączeń TCP. Średnie uwzględniają liczbę dostępnych próbek danej metryki.
- Zapis do PDF, CSV i JSON działa lokalnie. Eksport obejmuje dane zbiorcze. Jednostronicowy PDF jest po angielsku. Pliki w katalogu pobierania pozostają tam po wyczyszczeniu bazy.
- Opcja szczegółów wymaga najpierw włączenia historii i osobnego potwierdzenia. Po kliknięciu czasu próbki można zobaczyć procesy z aktywnym TCP, zdalne adresy i urządzenia z pamięci sąsiadów. W ustawieniach widać wielkość danych i liczbę szczegółowych wpisów. Wyłączenie opcji usuwa szczegóły. Wyłączenie całej historii usuwa też próbki zbiorcze.

## Jak sprawdziliśmy działanie

Testy obejmują dni z 23 i 25 godzinami w strefie Europe/Warsaw, znacznik strefy w eksporcie, brakujące metryki, restart licznika, zmianę zestawu kart, przerwę w pomiarze i zakres zapytań. W scenariuszu przeglądarkowym użyto próbki z maszyny GitHuba oraz symulowanego mostu do poleceń aplikacji. Osobno kod Rust wygenerował trzy pliki z tej próbki. W Linuksie sprawdzono odczyt danych z CSV i JSON oraz odczyt i renderowanie PDF w Popplerze.

## Poprawki i ograniczenia

- Usunęliśmy ryzyko przesunięcia niezapisanego transferu na godzinę po długiej przerwie. Przy wznowieniu lub przerwie powyżej 30 sekund AEGIS odrzuca tę część. W starszych rekordach bajty pozostają nieznane.
- Transfer jest przypisany do czasu zapisu próbki. Trafia tam do około minuty wcześniejszych pomiarów. Karty wirtualne i VPN mogą dublować ruch. Wynik nie służy do rozliczeń z dostawcą internetu. Brakuje wiarygodnych liczników bajtów dla pojedynczej aplikacji.
- Szczegóły obejmują do 24 grup połączeń i 24 urządzeń na próbkę. Są dostępne do 24 godzin. Archiwum może pominąć krótkie połączenia. Pamięć sąsiadów ma własny czas odczytu. Plik lokalnej bazy SQLite nie jest szyfrowany przez AEGIS. Przy wyłączonym programie usuwanie starych rekordów czeka na następne uruchomienie.
- Zakres 30 dni jest ruchomy. Brakuje raportu pełnego miesiąca kalendarzowego, trwałej historii alertów i osobnych raportów audytu. Nadal jest to wersja testowa.

## Kolejny etap

Mapa z lokalnym przypisaniem adresów do krajów, topologia urządzeń, poprawa wydajności i dalsze testy na docelowych systemach.

## Wyniki testów

| Przebieg | TypeScript | Rust |
| --- | ---: | ---: |
| Testy · Ubuntu, Xvfb | 25 | 23 |
| Testy · Windows | 25 | 20 |
| Publikacja · Windows | 25 | 20 |
| Publikacja · Ubuntu, Xvfb | 25 | 23 |

Wszystkie powyższe testy przeszły. Liczby dla Windows i Linuksa obejmują część wspólną. Oba systemy przeszły też test uruchomienia wersji desktopowej.

## Pomiary całej aplikacji

| Przebieg | Tryb | Próbki | Średnie CPU | Średnie USS (MiB) | Średnie RSS (MiB) | Maks. RSS (MiB) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Testy · Ubuntu, Xvfb | Zwykły | 19 | 8,33% | 296,3 | 543,1 | 548,5 |
| Testy · Ubuntu, Xvfb | ECO | 24 | 3,08% | 263,8 | 511,5 | 513,6 |
| Testy · Windows | Zwykły | 26 | 0,62% | 157,9 | 352,0 | 362,2 |
| Testy · Windows | ECO | 24 | 0,32% | 157,5 | 349,8 | 356,9 |
| Publikacja · Windows | Zwykły | 28 | 1,17% | 157,0 | 352,1 | 362,4 |
| Publikacja · Windows | ECO | 24 | 0,48% | 157,8 | 351,0 | 358,7 |
| Publikacja · Ubuntu, Xvfb | Zwykły | 20 | 8,89% | 293,6 | 540,0 | 541,9 |
| Publikacja · Ubuntu, Xvfb | ECO | 24 | 3,15% | 261,1 | 508,6 | 511,3 |

Pomiary obejmują aktywny panel i dostępne procesy potomne na maszynach wirtualnych GitHuba, po rozgrzaniu. USS opisuje pamięć prywatną. RSS może liczyć te same strony współdzielone wielokrotnie. To krótkie przebiegi. Nie potwierdzają osiągnięcia celu 150 MB RAM ani wpływu aplikacji na FPS. Potrzebne są dłuższe pomiary na Windows 11 i Fedorze KDE Wayland.

## Pobieranie po zalogowaniu do GitHuba

| Plik | Rozmiar w bajtach |
| --- | ---: |
| [AEGIS-0.5.0-linux-x86_64.AppImage](https://github.com/foidslayer1337/aegis/releases/download/v0.5.0/AEGIS-0.5.0-linux-x86_64.AppImage) | 82 598 392 |
| [AEGIS-0.5.0-linux-x86_64.rpm](https://github.com/foidslayer1337/aegis/releases/download/v0.5.0/AEGIS-0.5.0-linux-x86_64.rpm) | 4 185 418 |
| [AEGIS-0.5.0-windows-x64-portable.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.5.0/AEGIS-0.5.0-windows-x64-portable.exe) | 11 809 280 |
| [AEGIS-0.5.0-windows-x64-setup.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.5.0/AEGIS-0.5.0-windows-x64-setup.exe) | 3 037 662 |
| [SHA256SUMS.txt](https://github.com/foidslayer1337/aegis/releases/download/v0.5.0/SHA256SUMS.txt) | 398 |

Zweryfikowano tag i SHA-256 paczek oraz pliku kontrolnego. Repozytorium pozostaje prywatne. Zachowano poprzednie wydania. Jednorazową konfigurację publikacji usunięto z gałęzi głównej. Pliki nie mają podpisu wydawcy. Pełny test instalacji i aktualizacji na docelowych komputerach pozostaje do wykonania.
