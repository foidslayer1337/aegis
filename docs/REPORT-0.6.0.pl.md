# AEGIS 0.6.0 · Mapa połączeń i nowy wygląd

[Wydanie](https://github.com/foidslayer1337/aegis/releases/tag/v0.6.0) · [Kod](https://github.com/foidslayer1337/aegis/tree/a9900f7d92b972632f068eee97daea831fc60e31) · [Testy](https://github.com/foidslayer1337/aegis/actions/runs/49930290072) · [Publikacja](https://github.com/foidslayer1337/aegis/actions/runs/49931709582)

## Co jest dostępne

- **Mapa połączeń** przypisuje kraj do adresu zdalnego aktywnego TCP, jeśli adres występuje w bazie. Możesz filtrować po procesie, adresie, kraju oraz IPv4 i IPv6. Kliknięcie kraju przybliża mapę, a kliknięcie adresu otwiera listę odpowiednich połączeń.
- Mapa działa też dla zapisanej minuty z opcjonalnymi szczegółami. Korzysta z tej samej lokalnej bazy krajów. Dane otwarte w widoku minuty nadal podlegają ograniczeniu do 24 godzin.
- **Urządzenia → Topologia według kart** pokazuje bieżące trasy i pamięć sąsiadów na jednej karcie. Brama jest powiązana z urządzeniem tylko przy jednoznacznym dopasowaniu adresu oraz karty.
- Nowy wygląd ma ciemne panele na siatce, zielony akcent, wyraźne zaznaczenie bieżącej sekcji i krój monospace dla nagłówków, identyfikatorów i odczytów. Niebieski motyw nadal jest dostępny. Krój pochodzi z lokalnego systemu.

## Weryfikacja i poprawki

Sprawdziliśmy zliczanie połączeń, filtr rodziny adresów, dopasowanie trasy przy dwóch kartach, brak danych oraz zakresy prywatne i specjalne. Chromium otwiera mapę na danych z maszyny GitHuba oraz sprawdza widok historii i topologię na dwóch szerokościach. Bezpośrednie pobranie danych z DB-IP zwróciło 403. Zmieniliśmy źródło pobrania na dystrybucję tego samego zestawu Country Lite przez GitHub Releases z kontrolą SHA-256.

## Ograniczenia

Wynik dotyczy kraju przypisanego do IP w wydaniu bazy. VPN, CDN i hosting mogą wpływać na wynik. Punkty odpowiadają krajom i liczbie połączeń. Topologia oznacza przynależność do karty według odczytu systemu. Urządzenia spoza pamięci sąsiadów mogą się nie pojawić. Import danych odbywa się w trakcie kompilacji, a aplikacja odczytuje indeks offline.

Sprawdzony plik CSV zawiera 711 225 przedziałów adresów. Jego SHA-256 to `a3e8d736cbf8851ff2b1edd8fb78167c96fc8b056eec6d626651c626003d3506`.

IP Geolocation by [DB-IP](https://db-ip.com/), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Granice i pozycje etykiet na podstawie [Natural Earth](https://www.naturalearthdata.com/), skala 1:110m, wersja 5.1.2, domena publiczna.

## Kolejny etap

Lokalny analityk Ollama z podglądem danych, eksport audytu i kopia ustawień.

## Wyniki testów

| Przebieg | TypeScript | Rust |
| --- | ---: | ---: |
| Testy · Ubuntu, Xvfb | 30 | 26 |
| Testy · Windows | 30 | 23 |
| Publikacja · Windows | 30 | 23 |
| Publikacja · Ubuntu, Xvfb | 30 | 26 |

Wszystkie powyższe testy przeszły. Liczby dla Windows i Linuksa obejmują część wspólną. Oba systemy przeszły też test uruchomienia wersji desktopowej.

## Pomiary całej aplikacji

| Przebieg | Tryb | Próbki | Średnie CPU | Średnie USS (MiB) | Średnie RSS (MiB) | Maks. RSS (MiB) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Testy · Ubuntu, Xvfb | Zwykły | 19 | 3,47% | 275,6 | 521,6 | 524,0 |
| Testy · Ubuntu, Xvfb | ECO | 24 | 1,48% | 248,4 | 495,8 | 497,8 |
| Testy · Windows | Zwykły | 23 | 0,84% | 159,3 | 353,6 | 364,1 |
| Testy · Windows | ECO | 27 | 0,48% | 158,8 | 353,2 | 360,3 |
| Publikacja · Windows | Zwykły | 23 | 1,06% | 160,4 | 354,3 | 363,6 |
| Publikacja · Windows | ECO | 24 | 0,45% | 158,8 | 351,2 | 358,7 |
| Publikacja · Ubuntu, Xvfb | Zwykły | 19 | 2,27% | 276,3 | 521,6 | 522,3 |
| Publikacja · Ubuntu, Xvfb | ECO | 24 | 1,05% | 254,7 | 499,7 | 506,6 |

Pomiary obejmują aktywny panel i dostępne procesy potomne na maszynach wirtualnych GitHuba, po rozgrzaniu. USS opisuje pamięć prywatną. RSS może liczyć te same strony współdzielone wielokrotnie. To krótkie przebiegi. Nie potwierdzają osiągnięcia celu 150 MB RAM ani wpływu aplikacji na FPS. Potrzebne są dłuższe pomiary na Windows 11 i Fedorze KDE Wayland.

## Pobieranie po zalogowaniu do GitHuba

| Plik | Rozmiar w bajtach |
| --- | ---: |
| [AEGIS-0.6.0-linux-x86_64.AppImage](https://github.com/foidslayer1337/aegis/releases/download/v0.6.0/AEGIS-0.6.0-linux-x86_64.AppImage) | 85 514 744 |
| [AEGIS-0.6.0-linux-x86_64.rpm](https://github.com/foidslayer1337/aegis/releases/download/v0.6.0/AEGIS-0.6.0-linux-x86_64.rpm) | 8 804 203 |
| [AEGIS-0.6.0-windows-x64-portable.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.6.0/AEGIS-0.6.0-windows-x64-portable.exe) | 27 258 368 |
| [AEGIS-0.6.0-windows-x64-setup.exe](https://github.com/foidslayer1337/aegis/releases/download/v0.6.0/AEGIS-0.6.0-windows-x64-setup.exe) | 4 904 978 |
| [SHA256SUMS.txt](https://github.com/foidslayer1337/aegis/releases/download/v0.6.0/SHA256SUMS.txt) | 398 |

Zweryfikowano tag i SHA-256 paczek oraz pliku kontrolnego. Repozytorium pozostaje prywatne. Zachowano poprzednie wydania. Jednorazową konfigurację publikacji usunięto z gałęzi głównej. Pliki nie mają podpisu wydawcy. Pełny test instalacji i aktualizacji na docelowych komputerach pozostaje do wykonania.
