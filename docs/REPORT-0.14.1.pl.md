# AEGIS 0.14.1 · Lokalny rejestr MAC

[Prywatne wydanie](https://github.com/foidslayer1337/aegis/releases/tag/v0.14.1) dodaje import plików CSV z rejestrów IEEE MA-L, MA-M i MA-S. Instalatory Windows i Linux pochodzą z commita `bf652bb643ba3170d8c88fd506c87022a27f8235`.

## Użycie

W **Urządzenia → Rejestr MAC** wybierz do trzech plików CSV. Szczegóły urządzenia pokazują zarejestrowaną organizację i długość najdłuższego pasującego prefiksu. Rekord wskazuje rejestranta bloku. Marka urządzenia lub jego właściciel mogą być inni. Wpisy z lokalnie nadanym adresem i adresy bez dopasowania mają osobne oznaczenia.

Po udanym imporcie aplikacja zastępuje poprzedni indeks w pamięci. Usunięcie rejestru albo zamknięcie AEGIS czyści indeks. Adresy pocztowe z CSV są pomijane. Dopasowanie odbywa się w tej sesji bez przesyłania adresów MAC.

[Oficjalne pliki CSV IEEE](https://standards.ieee.org/products-programs/regauth/)

## Weryfikacja

- 46 testów TypeScript i build produkcyjny. Lokalne testy przeglądarkowe objęły import, błędny plik, adresy lokalnie nadane, nawigację i czyszczenie rejestru.
- [Windows i Linux CI](https://github.com/foidslayer1337/aegis/actions/runs/50421756679) zweryfikowały źródło wydania. Linuksowy test UI użył odczytów z runnera oraz kontrolowanego pliku CSV.
- [Workflow publikacji](https://github.com/foidslayer1337/aegis/actions/runs/50424761976) zweryfikował ponownie instalator i wersję portable Windows oraz paczki RPM i AppImage. Wydanie zawiera `SHA256SUMS.txt`.

Dalsze pozycje są w [statusie projektu](../PROJECT_STATUS.md).
