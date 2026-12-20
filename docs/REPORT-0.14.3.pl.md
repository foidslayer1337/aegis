# AEGIS 0.14.3 · Reverse lookup

[Prywatne wydanie z paczkami Windows i Linux](https://github.com/foidslayer1337/aegis/releases/tag/v0.14.3) zbudowano z commita `9553f898ff05bef20593b4982099794a94d82eee`.

W szczegółach urządzenia otwórz **Reverse lookup**, wybierz jeden adres i naciśnij **Zapytaj resolver**. AEGIS wymaga świeżego wpisu dla tego adresu na wybranym interfejsie. System może uzyskać nazwę ze źródeł lokalnych lub przesłać zapytanie do skonfigurowanego resolvera. Adresy IPv6 link-local wymagają zakresu interfejsu i są pomijane.

Wynik pokazuje nazwę zwróconą przez resolver systemowy, brak nazwy, chwilowy błąd lub przekroczenie czasu. Interfejs kończy oczekiwanie po ośmiu sekundach. Jeśli system nadal obsługuje zapytanie, drugie musi poczekać na jego zakończenie. Wyniki pozostają w widoku szczegółów. Odczyt pliku **hosts** nadal działa jako osobna akcja offline.

## Weryfikacja

- 46 testów frontendu i build produkcyjny. Kontrolowany test przeglądarkowy sprawdził wybór pojedynczego IPv4 lub IPv6, świadome uruchomienie zapytania i rozróżnienie nazwy od jej braku.
- 15 testów wyizolowanego kodu Rust oraz sprawdzenie typów pod Windows. Testy obejmują warunek aktualnego wpisu, ograniczenia adresów i interpretację odpowiedzi. Lokalny test resolvera użył wyłącznie adresu pętli zwrotnej.
- [Windows i Linux CI](https://github.com/foidslayer1337/aegis/actions/runs/50625282840) zweryfikowały kod aplikacji. [Pakowanie](https://github.com/foidslayer1337/aegis/actions/runs/50627298894) powtórzyło pełne testy Windows i Linux na commicie wydania z identycznym kodem. Wydanie zawiera instalator i wersję portable Windows, RPM, AppImage oraz `SHA256SUMS.txt`.

[Stan roadmapy](../PROJECT_STATUS.md)
