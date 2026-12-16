# AEGIS 0.1.0 · Raport pierwszego etapu

**Zakres** — fundament aplikacji desktopowej i wybrane funkcje monitorowania sieci. Wersja testowa do użytku prywatnego.

## Co działa w kodzie

- Przegląd CPU, RAM, GPU, używanych interfejsów oraz programów z największą liczbą zestawionych sesji TCP.
- Lista procesów z sortowaniem według CPU, RAM i PID. Przejście z procesu do listy pasujących gniazd. Dyski i dostępne czujniki.
- Wykres pobierania i wysyłania dla wszystkich kart lub konkretnej karty. Zakres 1, 5 lub 15 minut, podgląd odczytu kursorem, pauza i eksport CSV.
- Połączenia TCP i gniazda UDP na IPv4 oraz IPv6 z filtrem adresów, portów, PID i nazw procesów.
- Opcjonalna historia SQLite na 1, 7 lub 30 dni. Domyślnie wyłączona. W bazie nie ma listy procesów ani adresów IP. Zmniejszenie okresu wymaga potwierdzenia.
- Język polski i angielski, dwa kolory akcentu, ograniczenie animacji, odświeżanie co 2, 5 lub 10 sekund, wyszukiwarka pod Ctrl + K.

## Testy i poprawki

1. Pierwsza kompilacja wykryła niezgodność z API biblioteki sysinfo 0.40.5. Poprawiono obsługę błędów inicjalizacji, nazw interfejsów w formacie systemowym oraz iterację po dyskach i czujnikach.
2. Lokalny test Windows nie miał dostępu do tabel połączeń ani pętli zwrotnej. Sprawdzenia zachowano w CI. Wymagają odnalezienia własnego nasłuchu, aktywnego połączenia TCP oraz gniazda UDP z właściwym PID.
3. Testy modelu interfejsu objęły wartości zerowe, brak próbek, filtrowanie kart, grupowanie TCP, ustawienia i granice doby. Wykonano też test doby trwającej 25 godzin w strefie Europe/Warsaw.
4. Test interfejsu początkowo pozostawał w ustawieniach po zatwierdzeniu wyszukiwania. Poprawiono ustawianie fokusu oraz obsługę formularza. Ponowny test sprawdził wybór widoku i filtr PID, nawigację po sześciu ekranach, zmianę języka, pauzę i szerokości 820 oraz 1280 pikseli. Wykorzystano faktyczną próbkę z maszyny CI.
5. Oddzielny test uruchomienia otwiera skompilowaną aplikację, zbiera dane przez natywny kanał Tauri i oczekuje zakończenia po szesnastu próbkach na ekranie przeglądu.

## Wyniki walidacji

[Przebieg testów](https://github.com/foidslayer1337/aegis/actions/runs/49861332152) · [Kod poddany testom](https://github.com/foidslayer1337/aegis/tree/e326893f9a06fe13121f0192c3a098e077c0d47f)

GitHub Actions zakończyło przebieg pomyślnie na obu platformach. Windows zaliczył 7 testów Rust, Linux 6. Na obu platformach przeszło 6 testów modelu TypeScript. Osobno wykonano test interfejsu w Chromium i dwie próby uruchomienia wersji desktopowej. Liczby testów z różnych systemów obejmują część wspólną.

### Krótki pomiar wydajności

| Środowisko GitHuba | CPU samego modułu | Maks. RSS modułu | Średni czas próbki z JSON | Średnie CPU aplikacji | Średnie USS aplikacji | Średnie łączne RSS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Windows x64 | 0,079% | 19,19 MiB | 7,63 ms | 0,80% | 154,9 MiB | 350,5 MiB |
| Ubuntu 22.04 x86_64, Xvfb | 0,175% | 3,04 MiB | 7,78 ms | 7,31% | 293,5 MiB | 547,7 MiB |

Pomiar modułu obejmował 10 odstępów po 2 sekundy. W pomiarze pełnego okna zliczono widoczne procesy potomne i pominięto pierwszych 11 sekund. Pozostało 29 odczytów na Windowsie i 20 na Linuksie. RSS to pamięć rezydentna z możliwym wielokrotnym liczeniem stron współdzielonych. USS obejmuje strony unikatowe dla poszczególnych procesów. Wyniki dotyczą maszyn wirtualnych GitHuba, a nie komputera użytkownika. Nie potwierdzają osiągnięcia założeń pamięci ani długookresowego obciążenia komputera.

W [krótszym pomiarze początkowym](https://github.com/foidslayer1337/aegis/actions/runs/49859787246) pełne okno osiągnęło 5,39% CPU na Windowsie i 92,59% w Xvfb. Usunięto stałe animowanie wskaźnika i rozmycie paska, ograniczono animacje podczas odświeżania oraz wydłużono pomiar. Wyników nie należy traktować jako kontrolowanego porównania na tym samym sprzęcie. Przed wersją stabilną priorytetem pozostaje koszt renderowania na Linuksie i pamięć procesu webview.

### Dystrybucja

Wcześniejszy przebieg zakończył się błędem przechowywania artefaktów po wyczerpaniu dostępnego miejsca w GitHub Actions. Standardowy przebieg kompiluje, testuje i liczy sumy kontrolne. Przesłanie paczek do magazynu Actions uruchamia się wyłącznie ręcznie i wymaga dostępnego miejsca. Dla zatwierdzonego wydania testowego użyto osobnego procesu publikacji na GitHub Releases.

### Opublikowane pliki

[Wydanie prywatne v0.1.0](https://github.com/foidslayer1337/aegis/releases/tag/v0.1.0) · [Przebieg publikacji](https://github.com/foidslayer1337/aegis/actions/runs/49863532527)

| Pobieranie po zalogowaniu do GitHuba | Rozmiar w bajtach |
| --- | ---: |
| [AEGIS-0.1.0-linux-x86_64.AppImage](https://github.com/foidslayer1337/aegis/releases/download/v0.1.0/AEGIS-0.1.0-linux-x86_64.AppImage) | 82 049 528 |
| [AEGIS-0.1.0-linux-x86_64.rpm](https://github.com/foidslayer1337/aegis/releases/download/v0.1.0/AEGIS-0.1.0-linux-x86_64.rpm) | 3 777 180 |
| [AEGIS-0.1.0-windows-x64-portable.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.1.0/AEGIS-0.1.0-windows-x64-portable.exe) | 10 704 384 |
| [AEGIS-0.1.0-windows-x64-setup.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.1.0/AEGIS-0.1.0-windows-x64-setup.exe) | 2 787 375 |
| [SHA256SUMS.txt](https://github.com/foidslayer1337/aegis/releases/download/v0.1.0/SHA256SUMS.txt) | 398 |

GitHub potwierdził zgodność sum SHA-256 czterech paczek oraz pliku kontrolnego. Tag wydania wskazuje przetestowany commit. Publikacja nastąpiła w prywatnym repozytorium po ponownym zbudowaniu paczek, testach i uruchomieniu wersji desktopowych. Zwykła kompilacja ma uprawnienia do odczytu repozytorium. Jednorazową konfigurację wydania usunięto z gałęzi głównej.

W powtórzeniu przy publikacji okno Windows osiągnęło 0,80% CPU, 157,3 MiB USS i 350,5 MiB sumarycznego RSS. W Linuksie pod Xvfb było to 4,81% CPU, 291,4 MiB USS i 541,5 MiB sumarycznego RSS. Cele dotyczyły pracy w spoczynku, a w tych krótkich testach wyświetlano aktywny panel.

## Ograniczenia

Wykresy korzystają z liczników interfejsów. Ruch VPN może pojawić się na kilku kartach. Ranking aplikacji mierzy liczbę połączeń TCP. Nie można z niego wywnioskować transferu konkretnego programu. Kreska oznacza, że brakuje pomiaru. Dostępność GPU i temperatur zależy od sterownika. Nie ma jeszcze analizy DNS, wykrywania urządzeń, oceny bezpieczeństwa, powiadomień, sterowania zaporą, AI, usług w tle po zamknięciu okna ani automatycznego aktualizatora.

Pełne testy instalacji na Windows 11 oraz Fedora KDE Wayland, porównanie wskazań z urządzeniami fizycznymi, realna karta RTX, eksport pliku w środowisku użytkownika, wielogodzinny test bezczynności i wpływ na FPS pozostają do sprawdzenia. Wersja nie jest podpisana certyfikatem wydawcy.

## Kolejne priorytety

1. Zmierzyć dłuższą pracę na docelowych systemach, zwłaszcza w tle i podczas gry. Ograniczyć koszt odświeżania wykresów oraz mapowania gniazd.
2. Zweryfikować instalację, aktualizację i odinstalowanie na czystych profilach. Przygotować podpisy i procedurę przywracania poprzedniej wersji.
3. Rozszerzyć diagnostykę własnego komputera i pasywną historię lokalnych urządzeń. Ocenę bezpieczeństwa wprowadzić wraz z udokumentowanymi kryteriami i pokryciem pomiaru.
4. Przed Flatpakiem ustalić granicę między ograniczonym widokiem w piaskownicy a usługą hosta. Nie otwierać ogólnego dostępu do hosta.
