# AEGIS 0.7.0 · Lokalny analityk, audyt i kopia ustawień

[Wydanie](https://github.com/foidslayer1337/aegis/releases/tag/v0.7.0) · [Kod](https://github.com/foidslayer1337/aegis/tree/dd3dcd1747559d16db0579ba122d19d5f110b0f0) · [Testy](https://github.com/foidslayer1337/aegis/actions/runs/49934280214) · [Publikacja](https://github.com/foidslayer1337/aegis/actions/runs/49996366826)

## Co jest dostępne

- **Analityk** łączy się z Ollama pod adresem 127.0.0.1:11434 po kliknięciu. Wybierasz zainstalowany model GGUF i temat. Podgląd pokazuje dane przed zatwierdzeniem. Do wyjaśnienia trafiają liczby CPU, RAM, liczba obserwowanych połączeń TCP i sumy wyników audytu. Odpowiedź modelu pojawia się jako zwykły tekst.
- **Ochrona** zapisuje ostatni odczyt do PDF, CSV lub JSON. Raport zawiera źródło, odczytaną i oczekiwaną wartość. Brak danych ma osobny wynik.
- **Ustawienia** eksportują i odtwarzają wygląd, język, częstotliwość próbkowania i reguły alertów. Przywracanie wymaga podglądu i kliknięcia. Archiwum pomiarów, retencja i etykiety pozostają w obecnym profilu.

## Weryfikacja

Testy obejmują odpowiedź lokalnego serwera testowego, limit odpowiedzi, odmowę przekierowania i nieznany temat. W przeglądarce porównano wyświetlone liczby z danymi wysyłanymi do mostu testowego. Sprawdzono też odczyt pliku ustawień, błędne wartości i przywrócenie po zatwierdzeniu. Poppler wyrenderował dwa PDF-y, a skrypt porównał CSV i JSON z odczytem audytu.

## Ograniczenia

Testy nie oceniają jakości odpowiedzi faktycznego modelu. Do uruchomienia analityka potrzebujesz osobnej instalacji Ollama, lokalnego modelu i włączonego trybu local-only po stronie Ollama. Pliki zapisane w Pobranych są zarządzane przez użytkownika. Kopia ustawień nie zawiera danych, które pozwoliłyby odtworzyć pełny profil.

## Kolejny etap

Dłuższe pomiary ECO, odczyt Secure Boot, uruchomienie gotowych instalatorów i aplikacja towarzysząca na Androida.

## Wyniki testów

| Przebieg | TypeScript | Rust |
| --- | ---: | ---: |
| Testy · Ubuntu, Xvfb | 32 | 28 |
| Testy · Windows | 32 | 25 |
| Publikacja · Ubuntu, Xvfb | 32 | 28 |
| Publikacja · Windows | 32 | 25 |

Wszystkie powyższe testy przeszły. Liczby dla Windows i Linuksa obejmują część wspólną. Oba systemy przeszły też test uruchomienia wersji desktopowej.

## Pomiary całej aplikacji

| Przebieg | Tryb | Próbki | Średnie CPU | Średnie USS (MiB) | Średnie RSS (MiB) | Maks. RSS (MiB) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Testy · Ubuntu, Xvfb | Zwykły | 19 | 3,61% | 282,4 | 527,7 | 531,2 |
| Testy · Ubuntu, Xvfb | ECO | 24 | 1,38% | 249,3 | 498,4 | 504,3 |
| Testy · Windows | Zwykły | 22 | 0,80% | 161,7 | 362,9 | 373,7 |
| Testy · Windows | ECO | 24 | 0,48% | 159,8 | 360,9 | 367,7 |
| Publikacja · Ubuntu, Xvfb | Zwykły | 19 | 3,15% | 274,3 | 519,6 | 521,4 |
| Publikacja · Ubuntu, Xvfb | ECO | 24 | 1,13% | 246,6 | 492,3 | 495,6 |
| Publikacja · Windows | Zwykły | 25 | 0,96% | 164,4 | 369,1 | 379,2 |
| Publikacja · Windows | ECO | 24 | 0,58% | 162,6 | 364,2 | 370,8 |

Pomiary obejmują aktywny panel i dostępne procesy potomne na maszynach wirtualnych GitHuba, po rozgrzaniu. USS opisuje pamięć prywatną. RSS może liczyć te same strony współdzielone wielokrotnie. To krótkie przebiegi. Nie potwierdzają osiągnięcia celu 150 MB RAM ani wpływu aplikacji na FPS. Potrzebne są dłuższe pomiary na Windows 11 i Fedorze KDE Wayland.

## Pobieranie po zalogowaniu do GitHuba

| Plik | Rozmiar w bajtach |
| --- | ---: |
| [AEGIS-0.7.0-linux-x86_64.AppImage](https://github.com/foidslayer1337/aegis/releases/download/v0.7.0/AEGIS-0.7.0-linux-x86_64.AppImage) | 85 928 440 |
| [AEGIS-0.7.0-linux-x86_64.rpm](https://github.com/foidslayer1337/aegis/releases/download/v0.7.0/AEGIS-0.7.0-linux-x86_64.rpm) | 9 279 036 |
| [AEGIS-0.7.0-windows-x64-portable.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.7.0/AEGIS-0.7.0-windows-x64-portable.exe) | 28 519 936 |
| [AEGIS-0.7.0-windows-x64-setup.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.7.0/AEGIS-0.7.0-windows-x64-setup.exe) | 5 226 563 |
| [SHA256SUMS.txt](https://github.com/foidslayer1337/aegis/releases/download/v0.7.0/SHA256SUMS.txt) | 398 |

Zweryfikowano tag i SHA-256 paczek oraz pliku kontrolnego. Repozytorium pozostaje prywatne. Zachowano poprzednie wydania. Jednorazową konfigurację publikacji usunięto z gałęzi głównej. Pliki nie mają podpisu wydawcy. Pełny test instalacji i aktualizacji na docelowych komputerach pozostaje do wykonania.
