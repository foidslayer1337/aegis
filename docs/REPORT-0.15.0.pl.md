# AEGIS 0.15.0 · Monitorowanie w tle

Core to osobny proces uruchamiany na koncie zalogowanego użytkownika. Wybierz **Ustawienia → Uruchom w tle**, aby kolektor pracował po zamknięciu okna. Po ponownym otwarciu AEGIS odczyta ostatnią próbkę z Core. **Zatrzymaj proces w tle** kończy jego pracę i oddaje próbkowanie otwartemu oknu.

Core stosuje ustawioną retencję historii, szczegółów i archiwum urządzeń. Łączy się z interfejsem przez gniazdo uniksowe na Linuksie lub potok nazwany na Windowsie. System weryfikuje tożsamość konta, a blokada pliku zapewnia jednego właściciela zapisu w profilu. W trybie Core pauza dotyczy podglądu. Reguły alertów sesji wymagają otwartego okna.

## Weryfikacja

- 46 testów frontendu i build produkcyjny. Kontrolowany test przeglądarkowy sprawdził uruchamianie, pauzę podglądu i zatrzymanie przy szerokościach 820 i 1280 px.
- Test natywny na Windowsie i Linuksie sprawdził blokadę drugiego kolektora, zapis do SQLite po wyjściu pierwszego klienta, odczyt historii przez drugi proces i ponowne przejęcie pliku po zatrzymaniu. [Desktop CI](https://github.com/foidslayer1337/aegis/actions/runs/50655578139)
- Instalator i wersja portable Windows oraz RPM i AppImage powstały z commita `9b89d8f3bde73abcf3ffce64ef82fd49e0bba014`. Sprawdzono uruchamianie, dłuższe próbkowanie Eco i sumy SHA-256 paczek. [Weryfikacja wydania](https://github.com/foidslayer1337/aegis/actions/runs/50657393358) · [Prywatne wydanie](https://github.com/foidslayer1337/aegis/releases/tag/v0.15.0)

## Droga do 1.0

Radar 1.0 obejmuje pasywną inwentaryzację z tablic sąsiadów systemu, historię i eksport ze wskazaniem źródła danych. Dokończenie etapu Core obejmuje opcjonalny start przy logowaniu, nadzór procesu i bezpieczne usunięcie integracji z systemem. Otwarte są testy terenowe na Windows 11 oraz Fedora KDE Wayland. [Stan projektu](../PROJECT_STATUS.md)
