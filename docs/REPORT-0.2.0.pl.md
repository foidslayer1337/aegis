# AEGIS 0.2.0 · Urządzenia, diagnostyka i zdarzenia

[Pobierz wydanie](https://github.com/foidslayer1337/aegis/releases/tag/v0.2.0) · [Przetestowany kod](https://github.com/foidslayer1337/aegis/tree/6d309140ce7d4618e7898ceb0897dcb2edeeac39) · [Testy](https://github.com/foidslayer1337/aegis/actions/runs/49868175755) · [Publikacja](https://github.com/foidslayer1337/aegis/actions/runs/49869484491) · [Wersja 0.1.0](https://github.com/foidslayer1337/aegis/releases/tag/v0.1.0)

## Jak korzystać

1. W **Urządzeniach** kliknij węzeł na radarze. Zobaczysz adresy IP, MAC, kartę, stan wpisu i czas obserwacji. Zapisz własną nazwę i odszukaj ją przez **Ctrl + K**. Kliknięcie adresu IP otwiera listę pasujących gniazd na tym komputerze.
2. Jeśli zabraknie internetu, zajrzyj do **Diagnostyki**. Zobaczysz karty, adresy IP, bramy i metryki tras domyślnych. Przy braku adresu, samych adresach łącza lokalnego lub braku trasy dostaniesz wskazówkę, co sprawdzić. AEGIS nie wysyła zapytań testowych do routera, DNS ani internetu.
3. Dzwonek otwiera **Zdarzenia**. Pierwszy odczyt wyznacza stan początkowy. Dziennik pokazuje nowe i powracające wpisy, zmiany bram oraz nowo zauważone nasłuchy TCP na wszystkich lokalnych adresach danej rodziny. Widok przechowuje do 100 zmian do końca sesji.

## Jak odczytywać dane

- Radar korzysta z pamięci ARP i NDP systemu. Układ jest schematyczny. Brak sprzętu na radarze nie wyklucza jego obecności w sieci. Czas przy urządzeniu mówi, kiedy system pokazał wpis. Nie potwierdza, że sprzęt jest w tej chwili online.
- Adresy IPv4 i IPv6 przypisane do tego samego MAC na tej samej karcie tworzą jeden wpis. Urządzenie ze zmiennym MAC może pojawić się ponownie pod nową tożsamością. Zaufanie to etykieta użytkownika. Nie potwierdza właściciela urządzenia i nie zmienia zapory.
- Tabele odświeżają się przy pierwszym pomiarze po upływie 15 sekund. Po zniknięciu wpisu z tabeli urządzenie można zobaczyć przez maksymalnie 8 godzin przy kolejnych udanych odczytach w tej sesji. Limity to 1024 widoczne wpisy adresowe i 1280 bieżących lub niedawnych urządzeń. Radar pokazuje do ośmiu węzłów na stronę.
- Zmiany między odczytami mogą umknąć. Nowy nasłuch nie dowodzi dostępności portu z internetu. Zmiana widoczności PID może dać dodatkowe zdarzenie. Widok tras nie odwzorowuje wszystkich reguł VPN ani tras wielościeżkowych.
- W Linuksie odczyt wykorzystuje narzędzie `ip`. Gdy go zabraknie, możliwy jest częściowy odczyt IPv4 z `/proc/net/arp`. Windows korzysta z IP Helper.

## Zapisywanie i usuwanie danych

Nowe funkcje nie wymagają włączania historii SQLite. Jej format i identyfikator aplikacji pozostają bez zmian. Do pamięci lokalnej widoku trafiają tylko wybrane oznaczenia urządzeń wraz z nazwą karty, MAC, nazwą nadaną urządzeniu przez użytkownika i flagą zaufania. Limit wynosi 256 oznaczeń. Opcja **Zapomnij** usuwa jeden zapis, a **Wyczyść oznaczenia** usuwa wszystkie po potwierdzeniu. Wpisy widoczne w systemie mogą nadal pojawiać się na radarze.

## Testy i poprawki

Na obu systemach przeszło 14 testów logiki interfejsu. Windows zaliczył 9 testów Rust, a Ubuntu 22.04 zaliczyło 10. Część testów jest wspólna dla obu systemów. Wyniki potwierdzono ponownie przy budowie plików do wydania.

Chromium otworzył dziewięć widoków w szerokościach 820 i 1280 px na rzeczywistym odczycie z maszyny CI. Pierwsza próba obejmowała jedno urządzenie i jedną trasę. Sprawdzono zmianę nazwy, zapis zaufania, odświeżenie widoku, wyszukanie oznaczenia oraz usunięcie go. W dodatkowej lokalnej próbie na danych syntetycznych potwierdzono ograniczenia dla 1024 wpisów adresowych, 1280 urządzeń, 256 zapisanych oznaczeń i 100 zdarzeń.

- Adresy IPv4 i IPv6 grupują się według karty oraz MAC. Niepełny odczyt tabeli nie generuje serii zdarzeń po odzyskaniu danych. W teście sprawdzono też limit dziennika i wygasanie starych wpisów.
- Przejście z radaru korzysta z dokładnego filtra IP. Adres `192.0.2.1` nie dopasowuje `192.0.2.10`. Test obejmuje również adres IPv6 z identyfikatorem strefy.
- Test okna uruchamia skompilowany program, czeka na 16 próbek po natywnym kanale Tauri i sprawdza poprawne zakończenie. Surowych danych z maszyny testowej nie dołączono do wydania.

## Krótkie pomiary

| Przebieg | Próbki okna | CPU okna | USS (MiB) | RSS (MiB) | Szczyt RSS (MiB) | CPU modułu odczytu | Szczyt RSS modułu (MiB) | Próbka z JSON (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Testy · Windows | 22 | 0,67% | 153,3 | 346,9 | 357,1 | 0,159% | 18,90 | 7,78 |
| Testy · Ubuntu, Xvfb | 19 | 8,28% | 294,8 | 541,3 | 543,9 | 0,224% | 3,01 | 8,38 |
| Publikacja · Windows | 21 | 0,70% | 156,6 | 351,7 | 362,8 | 0,196% | 18,82 | 8,07 |
| Publikacja · Ubuntu, Xvfb | 20 | 8,10% | 292,6 | 539,4 | 542,4 | 0,200% | 3,02 | 8,59 |

CPU uwzględnia dostępne procesy potomne i liczbę procesorów logicznych. USS obejmuje strony unikatowe dla procesów, a sumaryczny RSS może liczyć te same strony współdzielone więcej niż raz. Pomiar aktywnego okna pomija początek uruchamiania. Nie jest to wielogodzinny test bezczynności ani pomiar FPS na komputerze użytkownika. Pamięć całej aplikacji przekracza cel 150 MB. W środowisku Xvfb również obciążenie CPU przekracza zakładane 1–2%. Wyniki dotyczą maszyn wirtualnych GitHuba.

## Paczki

| Plik | Rozmiar w bajtach |
| --- | ---: |
| [AEGIS-0.2.0-linux-x86_64.AppImage](https://github.com/foidslayer1337/aegis/releases/download/v0.2.0/AEGIS-0.2.0-linux-x86_64.AppImage) | 82 110 968 |
| [AEGIS-0.2.0-linux-x86_64.rpm](https://github.com/foidslayer1337/aegis/releases/download/v0.2.0/AEGIS-0.2.0-linux-x86_64.rpm) | 3 853 795 |
| [AEGIS-0.2.0-windows-x64-portable.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.2.0/AEGIS-0.2.0-windows-x64-portable.exe) | 10 785 280 |
| [AEGIS-0.2.0-windows-x64-setup.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.2.0/AEGIS-0.2.0-windows-x64-setup.exe) | 2 818 530 |
| [SHA256SUMS.txt](https://github.com/foidslayer1337/aegis/releases/download/v0.2.0/SHA256SUMS.txt) | 398 |

Wszystkie cztery pliki i listę sum sprawdzono względem SHA-256 zwróconych przez GitHuba. Tag wskazuje kod przetestowany na obu systemach. Jednorazową konfigurację publikacji usunięto z gałęzi głównej. Wersja jest prywatna, testowa i bez podpisu wydawcy. Do pobierania potrzebny jest zalogowany użytkownik z dostępem do repozytorium.

## Co pozostaje do sprawdzenia

1. Instalacja, aktualizacja z 0.1.0 i odinstalowanie na fizycznym Windows 11 oraz Fedorze KDE Wayland. Paczki zbudowano w CI, ale instalatory nie przeszły pełnego testu na tych systemach.
2. Zużycie pamięci i energii przy długiej pracy, po minimalizacji oraz w trakcie gry. Priorytetem jest koszt renderowania i częstotliwość odświeżania.
3. Dalsza diagnostyka DNS z jasno określonym zakresem obserwacji, powiadomienia systemowe i tryb zasobnika. Obecne zdarzenia są dostępne w oknie aplikacji. Zamknięcie okna kończy monitorowanie.
