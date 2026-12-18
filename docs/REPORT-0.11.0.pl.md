# AEGIS 0.11.0 · Sprawdź IP

[Wydanie](https://github.com/foidslayer1337/aegis/releases/tag/v0.11.0) · [Kod wydania](https://github.com/foidslayer1337/aegis/tree/a72fea616431df910b7e11bbc1f1e6b4d78348c9) · [Testy kodu](https://github.com/foidslayer1337/aegis/actions/runs/50368251362) · [Budowa i publikacja](https://github.com/foidslayer1337/aegis/actions/runs/50371215212)

## Co weszło

W widoku **Sprawdź IP / IP Intelligence** wklej IPv4, IPv6 albo adres z portem. Panel pokazuje zakres adresu, przypisanie kraju, numer systemu autonomicznego i nazwę jego operatora. Kliknięcie adresu zdalnego w Połączeniach lub przycisku obok adresu na Mapie otwiera wynik. Wyszukiwanie działa również przy wstrzymanym monitoringu.

Kraj pochodzi z DB-IP Country Lite, a ASN i operator z przypiętej migawki IPtoASN z czerwca 2026 r. Indeks ASN obejmuje 394 519 zakresów IPv4 oraz 94 917 IPv6 i ma 10 408 546 bajtów. Wyszukiwanie korzysta z danych dołączonych do programu. Formularz i wynik są przechowywane w pamięci widoku.

## Weryfikacja

- Przeszło 39 testów TypeScript, 30 testów Rust na Windowsie i 34 na Linuksie oraz 4 testy benchmarku. Chromium sprawdził 14 widoków przy 1280 i 820 px, w tym wyszukiwanie IPv4 i IPv6, odrzucenie nazwy hosta oraz obsługę adresu prywatnego.
- Przeszły testy instalacji NSIS, uruchomienia rozpakowanego RPM i AppImage, dłuższe próby Eco oraz weryfikacja podpisów na kopiach pakietów z jednorazowymi kluczami.
- Pierwsze CI PR-a zbudowało paczki i przeszło testy aplikacji. Upload do Actions zatrzymał limit miejsca. Wydanie używa prywatnego GitHub Releases. [Pierwszy przebieg](https://github.com/foidslayer1337/aegis/actions/runs/50365029997)

## Pomiary całej aplikacji

Krótkie przebiegi z pierwszego CI. USS liczy pamięć prywatną. Sumowane RSS może wielokrotnie liczyć pamięć współdzieloną. [Pomiary PR-a](https://github.com/foidslayer1337/aegis/actions/runs/50365029997)

| Platforma | Tryb | Średnie CPU | Średnie USS | Średnie RSS |
| --- | --- | ---: | ---: | ---: |
| Windows CI | Normal | 0,50% | 156,2 MiB | 353,3 MiB |
| Windows CI | Eco | 0,19% | 153,4 MiB | 349,2 MiB |
| Ubuntu CI, Xvfb | Normal | 2,31% | 265,1 MiB | 515,3 MiB |
| Ubuntu CI, Xvfb | Eco | 0,99% | 254,5 MiB | 504,5 MiB |

## Ograniczenia i kolejny priorytet

Przypisanie kraju i operatora może być nieaktualne. VPN, usługi chmurowe i adresy współdzielone wpływają na interpretację wyniku. Reverse DNS i reputacja IP pozostają otwarte. Rzeczywiste pomiary na Windowsie 11 i Fedorze KDE Wayland oraz wpływ na wydajność gry wymagają testów na docelowych komputerach.

Kolejny punkt fazy Network Intelligence to czas obserwacji połączeń, z uwzględnieniem pauzy i brakujących próbek. [Roadmapa](roadmap.md)

## Pobieranie

Wydanie podglądowe zawiera instalator i wersję portable na Windows x64, RPM i AppImage na Linux x86_64 oraz plik `SHA256SUMS.txt`. Do pobrania potrzebny jest dostęp do prywatnego repozytorium. [Paczki i sumy kontrolne](https://github.com/foidslayer1337/aegis/releases/tag/v0.11.0)
