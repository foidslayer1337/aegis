# AEGIS — MASTER ROADMAP V2
## From v0.13.0 to Production 1.0

Kontynuuj rozwój projektu AEGIS w repozytorium `foidslayer1337/aegis`.

Aktualny punkt odniesienia: AEGIS Desktop v0.13.0 oraz Android Companion v0.1.0.

Przed rozpoczęciem sprawdź aktualny stan gałęzi main, README, CHANGELOG, dokumentację, kod źródłowy, testy i ostatnie wydania.

Poniższa roadmapa zastępuje dotychczasową kolejność realizacji zadań. Nie implementuj ponownie istniejących funkcji. Jeżeli funkcja została częściowo wykonana, uzupełnij jej brakujące elementy.

Głównym celem jest stworzenie profesjonalnego produktu cyberbezpieczeństwa, który docelowo może być komercjalizowany.

---

## MILESTONE 01 — Network Intelligence

Target: v0.14

Zakres radaru na 1.0 obejmuje pasywną inwentaryzację z tablic sąsiadów systemu, źródła i ograniczenia dowodów, historię oraz eksport.

- [x] Obsługa IPv4 i IPv6.
- [x] Rozpoznawanie nazw hostów.
- [x] Odczyt rejestracji prefiksu MAC z lokalnego rejestru IEEE.
- [x] Reverse DNS.
- [ ] Opcjonalne sprawdzanie reputacji IP.
- [x] Historia pierwszego i ostatniego wykrycia urządzenia.
- [x] Rozróżnienie bieżących i wcześniejszych obserwacji oraz wpisów zachowanych w cache.
- [x] Ulepszona mapa urządzeń.
- [x] Eksport inwentaryzacji sieci.

Kryteria odbioru zakresu 1.0 obejmują testy odczytu IPv4 i IPv6, pustego i częściowego wyniku, retencji oraz eksportu. Stan wpisu odzwierciedla dowód dostępny w systemie. Status urządzenia pozostaje nieznany przy braku obserwacji.

Poza zakresem radaru 1.0 są aktywne wykrywanie urządzeń oraz enumeracja dostępnych portów i usług. Reputacja IP pozostaje funkcją opcjonalną.

## MILESTONE 02 — AEGIS Core Service

Target: v0.15

Zaprojektuj niezależny backend monitorujący, który nie wymaga ciągłego działania interfejsu graficznego.

- [x] Oddzielenie collectora od UI.
- [ ] Windows Service lub odpowiednia usługa użytkownika.
- [ ] Linux systemd service.
- [x] Bezpieczne lokalne IPC.
- [x] Uwierzytelnianie i autoryzacja komunikacji IPC.
- [ ] Opcjonalny autostart.
- [ ] Close to tray. Implemented on the development branch. Native Windows and Fedora KDE Wayland verification remains open.
- [x] Monitoring po zamknięciu interfejsu.
- [ ] Automatyczne odzyskiwanie po awarii.
- [x] Kontrolowane zatrzymywanie usługi.
- [ ] Bezpieczna deinstalacja usługi.
- [x] Minimalne wymagane uprawnienia.
- [ ] Osobny komponent uprzywilejowany wyłącznie dla operacji, które tego wymagają.

Nie uruchamiaj całej aplikacji jako administrator lub root.

Acceptance criteria: zamknięcie i ponowne otwarcie UI nie powoduje utraty ciągłości monitorowania. Użytkownik może całkowicie zatrzymać usługę.

## MILESTONE 03 — Application Traffic Monitor

Target: v0.16

Na gałęzi rozwojowej działa pierwszy przekrój implementacji dla obserwowanych połączeń TCP na Linuksie. Obejmuje licznik jądra, przypisanie do procesu, ranking i historię do 15 minut w pamięci. Pełny test źródła systemowego, Windows, UDP i długotrwała retencja pozostają otwarte.

- [ ] Rzeczywisty download i upload per aplikacja.
- [ ] Aktualna przepustowość per proces.
- [ ] Dzienne, tygodniowe i miesięczne zużycie danych.
- [ ] Ranking aplikacji według transferu.
- [ ] Historia transferu konkretnej aplikacji.
- [ ] Rozróżnianie ruchu lokalnego i internetowego.
- [ ] Obsługa TCP i UDP.
- [ ] Obsługa IPv4 i IPv6.
- [ ] Poprawna obsługa zakończonych procesów i ponownie użytych PID.
- [ ] Informacja o ruchu, którego nie można przypisać do procesu.
- [ ] Wykresy transferu poszczególnych aplikacji.
- [ ] Konfigurowalne alerty zużycia danych.

Przeprowadź research ETW/WFP na Windowsie oraz eBPF na Linuxie. Wybierz rozwiązanie na podstawie rzeczywistej kompatybilności, dokładności, uprawnień i narzutu wydajnościowego.

Nie instaluj eksperymentalnych sterowników wymagających wyłączenia zabezpieczeń systemowych.

Acceptance criteria: porównaj pomiary z kontrolowanym transferem pliku o znanym rozmiarze. Udokumentuj zakres błędu i ograniczenia.

## MILESTONE 04 — DNS Intelligence

Target: v0.17

- [ ] Opcjonalne monitorowanie zapytań DNS własnego komputera.
- [ ] Historia domen.
- [ ] Czas zapytania i odpowiedzi.
- [ ] Typy rekordów DNS.
- [ ] Status odpowiedzi.
- [ ] Powiązanie domen z procesami, kiedy dostępne.
- [ ] Najczęściej odpytywane domeny.
- [ ] Filtrowanie i wyszukiwanie.
- [ ] Lokalne listy obserwowanych domen.
- [ ] Opcjonalne źródła reputacji domen.
- [ ] Eksport historii.
- [ ] Konfigurowalna retencja.
- [ ] Jasne ograniczenia dotyczące DoH, DoT i VPN.

Nie przechwytuj szyfrowanej komunikacji przez instalowanie własnych certyfikatów MITM. Nie zapisuj historii DNS bez świadomego włączenia funkcji.

## MILESTONE 05 — Packet Inspector

Target: v0.18

Stwórz lekki moduł diagnostyczny inspirowany analizatorami pakietów.

- [ ] Opcjonalne przechwytywanie ruchu na wybranym własnym interfejsie.
- [ ] Lista pakietów na żywo.
- [ ] Timestamp.
- [ ] Source IP i destination IP.
- [ ] Porty.
- [ ] Protokół.
- [ ] Rozmiar pakietu.
- [ ] Podstawowe informacje o nagłówkach.
- [ ] Filtrowanie.
- [ ] Pause/resume.
- [ ] Statystyki protokołów.
- [ ] Eksport PCAP.
- [ ] Ograniczony bufor pamięci.
- [ ] Informacja o utraconych pakietach.
- [ ] Import własnych plików PCAP do analizy offline.

Zweryfikuj licencje i warunki redystrybucji Npcap/libpcap przed integracją komercyjną.

Domyślnie ogranicz zbieranie danych do metadanych. Pełny capture musi być świadomie uruchamiany przez użytkownika, ograniczony czasowo i wyraźnie oznaczony.

Nie próbuj zastępować całego Wiresharka.

## MILESTONE 06 — Advanced Network Diagnostics

Target: v0.19

- [ ] Ping.
- [ ] Traceroute.
- [ ] Packet loss.
- [ ] Jitter.
- [ ] Test rozwiązywania nazw DNS.
- [ ] Test dostępności bramy domyślnej.
- [ ] Test połączenia internetowego.
- [ ] Diagnostyka DHCP.
- [ ] Diagnostyka IPv4 i IPv6.
- [ ] Diagnostyka konfliktów adresów.
- [ ] Analiza tablicy routingu.
- [ ] Diagnostyka VPN.
- [ ] Historia problemów z połączeniem.
- [ ] Opcjonalny test prędkości internetu z informacją o zużyciu danych.
- [ ] Automatyczny raport diagnostyczny.
- [ ] Konkretne rekomendacje naprawy problemów.

Acceptance criteria: przetestuj scenariusze braku internetu, niedziałającego DNS, niedostępnej bramy i utraty pakietów.

## MILESTONE 07 — Threat Detection Engine

Target: v0.20

Zbuduj rzeczywisty, wyjaśnialny silnik reguł bezpieczeństwa.

- [ ] Modularny system reguł.
- [ ] Konfigurowalne poziomy istotności.
- [ ] Nowe urządzenia w sieci.
- [ ] Nowe usługi nasłuchujące.
- [ ] Nietypowe połączenia wychodzące.
- [ ] Nagłe skoki transferu.
- [ ] Zmiany konfiguracji DNS.
- [ ] Zmiany bramy domyślnej.
- [ ] Zmiany autostartu.
- [ ] Zmiany istotnych ustawień bezpieczeństwa.
- [ ] Opcjonalne lokalne listy reputacji.
- [ ] Korelacja powiązanych zdarzeń.
- [ ] Deduplikacja alertów.
- [ ] Allowlist.
- [ ] Własne reguły użytkownika.
- [ ] Wyjaśnienie każdego alertu.
- [ ] Możliwość oznaczenia false positive.

Rozszerz Security Audit o aktualizacje systemu, szyfrowanie dysków, zaporę, konfigurację usług, autostart i dostępne mechanizmy ochrony.

Nie nazywaj zwykłego nietypowego połączenia potwierdzonym atakiem. Każdy alert musi zawierać dowody i ograniczenia.

## MILESTONE 08 — Firewall Management

Target: v0.21

- [ ] Odczyt aktualnych reguł zapory.
- [ ] Blokowanie dostępu aplikacji do internetu.
- [ ] Przywracanie dostępu.
- [ ] Reguły dla wybranych adresów IP.
- [ ] Reguły portów i protokołów.
- [ ] Tymczasowe reguły.
- [ ] Historia zmian.
- [ ] Import i eksport reguł AEGIS.
- [ ] Wykrywanie konfliktów.
- [ ] Podgląd zmian przed zastosowaniem.
- [ ] Cofanie zmian.
- [ ] Integracja z Connection Monitor.

Używaj natywnych mechanizmów zapory Windows oraz firewalld/nftables na Linuxie, zależnie od kompatybilności.

AEGIS może zarządzać własnymi regułami, ale nie może nadpisywać całej istniejącej konfiguracji zapory.

Acceptance criteria: wszystkie operacje modyfikujące firewall wymagają autoryzacji użytkownika, testów w izolowanym środowisku i zweryfikowanego rollbacku.

## MILESTONE 09 — Emergency Lockdown

Target: v0.22

- [ ] Tymczasowa izolacja własnego komputera od internetu.
- [ ] Blokowanie wybranych aplikacji.
- [ ] Konfigurowalny czas blokady.
- [ ] Wyraźny wskaźnik aktywnej izolacji.
- [ ] Automatyczne przywrócenie po upływie czasu.
- [ ] Lokalny mechanizm awaryjnego odblokowania.
- [ ] Odzyskiwanie po awarii aplikacji.
- [ ] Odzyskiwanie po restarcie systemu.
- [ ] Dziennik wszystkich zmian.
- [ ] Ochrona przed przypadkową trwałą utratą połączenia.

Nie implementuj automatycznej izolacji na podstawie decyzji AI.

## MILESTONE 10 — Investigation Workspace

Target: v0.23

Rozbuduj istniejący Network Time Machine.

- [ ] Interaktywna oś czasu.
- [ ] Historia połączeń aplikacji.
- [ ] Historia transferu.
- [ ] Historia urządzeń.
- [ ] Korelacja zdarzeń DNS, połączeń i alertów.
- [ ] Wyszukiwanie historycznych adresów IP.
- [ ] Wyszukiwanie historycznych domen.
- [ ] Zakładki i notatki użytkownika.
- [ ] Tworzenie lokalnych spraw dotyczących incydentów.
- [ ] Eksport materiału diagnostycznego.
- [ ] Porównywanie okresów aktywności.
- [ ] Konfigurowalne limity przestrzeni dyskowej.
- [ ] Kontrola retencji poszczególnych kategorii danych.
- [ ] Bezpieczne usuwanie historii na żądanie.
- [ ] Ocena możliwości szyfrowania wrażliwych danych lokalnych.

Rozbuduj AI Analyst o analizę wybranych zdarzeń, wyjaśnianie wyników audytu, korelację obserwacji i generowanie raportów.

AI musi rozróżniać obserwacje, hipotezy i potwierdzone informacje. Nie może samodzielnie wykonywać poleceń systemowych.

## MILESTONE 11 — Power User Experience

Target: v0.24

Grupą docelową są użytkownicy Linuxa, programiści, cybersecurity enthusiasts, uczestnicy hackathonów i osoby korzystające regularnie z terminala.

Design direction:

- Professional terminal-native workspace.
- SOC dashboard.
- Minimalistyczna estetyka TUI.
- JetBrains Mono lub podobny font monospace z odpowiednią licencją.
- OLED black.
- Emerald, amber i neutral gray.
- Wysoka gęstość informacji.
- Czytelne tabele.
- Brak zbędnych ozdobników.
- Brak tandetnego Matrix aesthetic.

Funkcjonalności:

- [ ] Rozbudowana Command Palette.
- [ ] Komendy do nawigacji i filtrowania.
- [ ] Własne skróty klawiszowe.
- [ ] Zapisywanie filtrów.
- [ ] Personalizacja dashboardu.
- [ ] Zmiana rozmiarów paneli.
- [ ] Widok pełnoekranowy.
- [ ] Compact mode.
- [ ] Motywy kolorystyczne.
- [ ] Konfigurowalne kolumny tabel.
- [ ] Obsługa wielu monitorów.
- [ ] AEGIS CLI do odczytu danych i generowania raportów.
- [ ] Wbudowana dokumentacja poleceń.

Zachowaj istniejący design v0.13 jako fundament. Nie wykonuj kolejnego pełnego redesignu bez uzasadnienia.

## MILESTONE 12 — Performance and Reliability

Target: v0.25

- [ ] Profilowanie backendu.
- [ ] Profilowanie frontendu.
- [ ] Optymalizacja WebView.
- [ ] Redukcja zbędnych renderów.
- [ ] Wirtualizacja dużych tabel.
- [ ] Adaptacyjne próbkowanie.
- [ ] Optymalizacja zapytań SQLite.
- [ ] Limity pamięci dla buforów.
- [ ] Testy wycieków pamięci.
- [ ] Testy 24-godzinnego działania.
- [ ] Testy 72-godzinnego działania.
- [ ] Testy sleep/wake.
- [ ] Testy zmian interfejsów sieciowych.
- [ ] Testy działania z VPN.
- [ ] Testy podczas grania.
- [ ] Testy wysokiego obciążenia sieci.
- [ ] Testy na Windows 11 i Fedora KDE Wayland.

Cele wydajnościowe:

- Cała aplikacja poniżej 150 MB RAM w trybie podstawowym, jeśli technicznie osiągalne.
- Średnio poniżej 1–2% CPU w idle.
- Minimalny wpływ na FPS i frame times.
- Brak niekontrolowanego wzrostu bazy danych.

Raportuj rzeczywiste wyniki. Jeżeli cele nie zostały osiągnięte, nie oznaczaj milestone jako ukończonego bez udokumentowania problemu i decyzji dotyczącej dalszej optymalizacji.

## MILESTONE 13 — Production Security

Target: v0.26

- [ ] Threat model całej aplikacji.
- [ ] Audyt uprawnień.
- [ ] Audyt IPC.
- [ ] Audyt Tauri capabilities.
- [ ] Audyt zależności.
- [ ] SBOM.
- [ ] Weryfikacja licencji.
- [ ] Bezpieczne przechowywanie kluczy API.
- [ ] Walidacja wszystkich danych wejściowych.
- [ ] Testy fuzzing dla parserów.
- [ ] Testy odporności na uszkodzone pliki.
- [ ] Podpisywanie aktualizacji.
- [ ] Weryfikacja podpisów.
- [ ] Produkcyjny mechanizm aktualizacji.
- [ ] Bezpieczne zarządzanie kluczami podpisującymi.
- [ ] Mechanizm odzyskiwania po nieudanej aktualizacji.
- [ ] Instalatory Windows.
- [ ] RPM i AppImage.
- [ ] Ocena wykonalności ograniczonego klienta Flatpak.
- [ ] SECURITY.md i procedura zgłaszania podatności.
- [ ] Przygotowanie do niezależnego audytu bezpieczeństwa.

Nie umieszczaj prywatnych kluczy w repozytorium. Nie wyłączaj Secure Boot, antywirusa ani innych zabezpieczeń w celu uruchomienia AEGIS.

## MILESTONE 14 — AEGIS Companion

Target: v0.27

Rozbuduj istniejącą aplikację Android.

- [ ] Bezpieczne parowanie z komputerem.
- [ ] Jednorazowy kod lub QR.
- [ ] Szyfrowana komunikacja.
- [ ] Uwierzytelnianie obu urządzeń.
- [ ] Monitoring CPU, RAM i sieci na żywo.
- [ ] Podgląd alertów.
- [ ] Podgląd urządzeń.
- [ ] Podgląd raportów.
- [ ] Powiadomienia.
- [ ] Monitoring wielu własnych komputerów.
- [ ] Odwoływanie dostępu sparowanych urządzeń.
- [ ] Domyślny tryb read-only.
- [ ] Brak obowiązkowej chmury.
- [ ] Brak automatycznego wystawiania portów do internetu.

Dostęp zdalny spoza sieci lokalnej może zostać dodany później przy wykorzystaniu bezpiecznej, świadomie skonfigurowanej infrastruktury.

iOS Companion pozostaje opcjonalny do czasu ukończenia stabilnej wersji desktopowej.

## MILESTONE 15 — Commercial Readiness and Public Beta

Target: v0.90

- [ ] Sprawdzenie dostępności nazwy AEGIS i praw do marki.
- [ ] Weryfikacja praw do kodu i zależności.
- [ ] Profesjonalne README po angielsku.
- [ ] Dokumentacja użytkownika.
- [ ] Onboarding.
- [ ] FAQ.
- [ ] Troubleshooting.
- [ ] Strona produktowa.
- [ ] Screenshoty.
- [ ] Film demonstracyjny.
- [ ] Polityka prywatności.
- [ ] Warunki licencyjne.
- [ ] Ocena obowiązków prawnych związanych ze sprzedażą w UE.
- [ ] Plan AEGIS Community i AEGIS Pro.
- [ ] Zebranie opinii prawdziwych użytkowników.
- [ ] Priorytetyzacja zgłoszonych błędów.
- [ ] Weryfikacja gotowości do płatnej dystrybucji.

Nie publikuj prywatnego kodu źródłowego ani nie zmieniaj widoczności repozytorium bez osobnej decyzji właściciela.

Nie wdrażaj płatności przed zweryfikowaniem modelu biznesowego.

## MILESTONE 16 — AEGIS 1.0

- [ ] Brak znanych błędów krytycznych.
- [ ] Wszystkie wymagane funkcje podstawowe działają.
- [ ] Testy regresji zakończone.
- [ ] Niezależna weryfikacja bezpieczeństwa.
- [ ] Testy na rzeczywistych komputerach.
- [ ] Stabilne instalatory.
- [ ] Bezpieczne aktualizacje.
- [ ] Kompletna dokumentacja.
- [ ] Jasno opisane ograniczenia.
- [ ] Gotowy proces obsługi zgłoszeń.
- [ ] Stabilne wydanie 1.0.

---

# EXECUTION PROTOCOL

Przestrzegaj następujących zasad podczas każdej sesji:

1. Przeczytaj MASTER_ROADMAP.md.
2. Przeczytaj PROJECT_STATUS.md.
3. Sprawdź aktualny stan repozytorium.
4. Wybierz pierwszy nieukończony milestone.
5. Rozbij go na konkretne zadania techniczne.
6. Zaimplementuj funkcje.
7. Dodaj testy.
8. Uruchom testy i kompilację.
9. Sprawdź regresje.
10. Zaktualizuj dokumentację.
11. Zaktualizuj CHANGELOG.
12. Zaktualizuj PROJECT_STATUS.md.
13. Zapisz zmiany w repozytorium.
14. Opublikuj przetestowane prywatne wydanie zgodnie z udzielonymi uprawnieniami.
15. Przejdź do kolejnego zadania, jeżeli dostępny czas i możliwości na to pozwalają.

# PERSISTENT PROJECT MEMORY

Utwórz w repozytorium następujące pliki:

- `MASTER_ROADMAP.md` — pełna roadmapa.
- `PROJECT_STATUS.md` — rzeczywisty stan projektu.
- `NEXT_TASKS.md` — maksymalnie pięć kolejnych zadań.
- `KNOWN_ISSUES.md` — błędy i ograniczenia.
- `docs/DECISIONS.md` — decyzje architektoniczne.

PROJECT_STATUS.md musi zawierać:

- Current version.
- Current milestone.
- Completed tasks.
- Partially implemented tasks.
- Remaining tasks.
- Blockers.
- Test results.
- Last successful build.
- Last release.
- Exact next action.

Aktualizuj te pliki przed zakończeniem każdej sesji, aby kolejny model mógł kontynuować bez utraty kontekstu.

# NON-NEGOTIABLE RULES

- No fake data.
- No placeholder functionality.
- No unnecessary rewrites.
- No silent regressions.
- No fake test results.
- No disabling OS security.
- No uncontrolled privileged operations.
- No unnecessary dependencies.
- No random changes outside the current milestone.
- No repeated implementation of existing features.
- No marking untested functionality as complete.

Rozróżniaj statusy: NOT STARTED, IN PROGRESS, IMPLEMENTED, TESTED, VERIFIED, BLOCKED.

Nie oznaczaj funkcji jako VERIFIED wyłącznie dlatego, że kod się kompiluje.

Nie poświęcaj całej sesji na kosmetyczne zmiany, jeżeli ważne moduły pozostają niezaimplementowane.

Jeżeli wystąpi rzeczywisty blocker, udokumentuj go i przejdź do niezależnego zadania. Nie omijaj wymagań bezpieczeństwa.

Masz swobodę podejmowania odwracalnych decyzji technicznych. Wymagaj świadomej zgody przy ryzykownych operacjach systemowych, publikacji publicznej, kosztach i zmianach prawnych.

Continue from the current repository state.

Follow the roadmap. Build real functionality. Test everything. Maintain continuity.

AEGIS — Know your system. Control your network.
