# AEGIS 0.12.0 · Czas obserwacji TCP

[Wydanie](https://github.com/foidslayer1337/aegis/releases/tag/v0.12.0) · [Kod wydania](https://github.com/foidslayer1337/aegis/tree/1eb3d344e9934271a2649b362bdb094a63ce8d04) · [Testy kodu](https://github.com/foidslayer1337/aegis/actions/runs/50386139427) · [Budowa i publikacja](https://github.com/foidslayer1337/aegis/actions/runs/50388906691)

## Co weszło

W widoku **Połączenia / Connections** kolumna **Czas obserwacji / Observed for** pokazuje czas od pierwszego do ostatniego pasującego odczytu zestawionego połączenia TCP. Pierwsza próbka pokazuje 0 s. Odczyty z pamięci podręcznej Eco zachowują poprzednią wartość.

Pomiar jest resetowany po wznowieniu próbkowania, braku pełnej tablicy TCP, przerwie od 30 sekund, zniknięciu gniazda lub utracie ciągłości jego tożsamości. Dane pomiaru pozostają w bieżącym widoku i pamięci kolektora.

## Weryfikacja

Lokalnie przeszło 39 testów frontendu i sześć testów modułu gniazd z rzeczywistym połączeniem loopback. Chromium zweryfikował wartość początkową, późniejszy odczyt, kreskę dla UDP, pauzę, wznowienie, filtr adresu i układ przy 820 px.

Pełne Desktop CI wykonało 33 testy Rust na Windowsie i 37 na Ubuntu. Na obu platformach przeszła kompilacja i próba uruchomienia. Na Linuksie scenariusz Chromium sprawdził nową kolumnę z natywnej próbki. Wydanie zbudowało paczki z tego samego commitu i sprawdziło ich rozruch, instalację oraz podpisy testowe.

## Pomiary całej aplikacji

Krótkie przebiegi Desktop CI. USS opisuje pamięć prywatną. Sumowane RSS może wielokrotnie liczyć pamięć współdzieloną. [Pomiary](https://github.com/foidslayer1337/aegis/actions/runs/50386139427)

| Platforma | Tryb | Średnie CPU | Średnie USS | Średnie RSS |
| --- | --- | ---: | ---: | ---: |
| Windows CI | Normal | 0,90% | 158,0 MiB | 359,8 MiB |
| Windows CI | Eco | 0,48% | 153,6 MiB | 351,2 MiB |
| Ubuntu CI, Xvfb | Normal | 3,05% | 261,0 MiB | 502,7 MiB |
| Ubuntu CI, Xvfb | Eco | 1,13% | 246,2 MiB | 493,4 MiB |

## Granice pomiaru

Połączenie zestawione przed pierwszą próbką zaczyna pomiar od 0 s. Szybkie ponowne zestawienie z identycznymi danymi może umknąć między próbkami. Linux wykorzystuje również identyfikator gniazda, gdy system go udostępnia. Zmiana zegara lub brak pełnego odczytu skracają obserwację. Testy rozruchu przeprowadzono na runnerach CI, a pomiary sprzętowe Windows 11 i Fedora KDE Wayland pozostają otwarte.

## Pobieranie

Prywatne wydanie obejmuje instalator i wersję portable na Windows x64, RPM i AppImage na Linux x86_64 oraz plik `SHA256SUMS.txt`. [Paczki i sumy kontrolne](https://github.com/foidslayer1337/aegis/releases/tag/v0.12.0)
