# AEGIS 0.13.0 · Konsola i zakresy ASN

[Wydanie](https://github.com/foidslayer1337/aegis/releases/tag/v0.13.0) · [Kod wydania](https://github.com/foidslayer1337/aegis/tree/ea65c0ccf787621a29d8393bcf4d31c193ce0d93) · [Testy kodu](https://github.com/foidslayer1337/aegis/actions/runs/50411467695) · [Budowa i publikacja](https://github.com/foidslayer1337/aegis/actions/runs/50413568826)

## Co weszło

Pulpit używa zwartej nawigacji, ciemnych paneli, pisma o stałej szerokości w interfejsie roboczym i wspólnego pasa telemetrii. Ctrl+K otwiera polecenia AEGIS. `ip 1.1.1.1` otwiera lokalny odczyt IP, a `conn pid:1234` stosuje filtr w tabeli połączeń.

Sprawdź IP pokazuje przedział przypisany do znalezionego rekordu IPtoASN. Przycisk **Pokaż połączenia** otwiera filtr dla badanego adresu. Filtr uwzględnia równoważne zapisy IPv6 oraz adresy IPv4 odwzorowane w IPv6.

## Testy

Lokalnie przeszło 40 testów frontendu i pięć testów bazy geograficznej. Przeglądarka sprawdziła polecenia, przedział ASN, filtr po przejściu z IP Intelligence oraz układ przy 1280 i 820 px.

Desktop CI zweryfikował kompilację i próbę uruchomienia na Windowsie i Ubuntu. Na Linuksie Chromium wykorzystał dane z natywnej próbki. Wydanie zbudowało paczki z tego samego commitu i sprawdziło ich rozruch, instalację oraz podpisy testowe.

## Granice danych

Przedział pochodzi z przypiętej migawki IPtoASN z czerwca 2026 r. Wynik może odbiegać od bieżącego routingu. Widok poleceń obsługuje akcje aplikacji. Pomiary całej aplikacji na docelowym sprzęcie Windows 11 i Fedora KDE Wayland pozostają otwarte.

## Pobieranie

Prywatne wydanie obejmuje instalator i wersję portable na Windows x64, RPM i AppImage na Linux x86_64 oraz plik `SHA256SUMS.txt`. [Paczki i sumy kontrolne](https://github.com/foidslayer1337/aegis/releases/tag/v0.13.0)
