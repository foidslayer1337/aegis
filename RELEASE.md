## AEGIS 0.6.0 · Offline connection map and adapter topology

- **Mapa połączeń / Connection map** shows the countries associated with observed established TCP peers. Select a country to focus the map, or filter by process, IP family and remote endpoint. Local, private, special and unknown addresses are counted separately.
- **Historia / History** can open the same map for a retained minute when optional details were enabled. No retroactive collection.
- **Urządzenia / Devices** now groups current default routes and cached neighbors by interface. Choose a device to see the existing detail panel. The diagram does not infer a physical wiring layout.
- The desktop now uses a dark console layout, monospace typography for headings and telemetry, and stronger selection markers in both color themes.
- The country database ships in the application. No endpoint addresses leave AEGIS for lookups. Results are approximate and reflect the included edition. VPNs and CDNs affect attribution. Counts describe sockets. They cannot measure bytes per country or identify attacks.

IP Geolocation by [DB-IP](https://db-ip.com/), Country Lite, December 2026. Converted to a local interval index under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Simplified map from [Natural Earth](https://www.naturalearthdata.com/).

### Installation

Windows x64 and Linux x86_64. Download the Windows setup executable or the standalone executable. On Fedora, prefer the RPM. Linux uses iproute2 for neighbor and route data. The alternative AppImage needs executable permission.

The interface starts in Polish. English is available under **Ustawienia → Język**. Press **Ctrl + K** to search. History is local and disabled by default.

This is an unsigned private preview. Keep OS protections enabled and verify the checksum file. Some counters can be unavailable. The app does not inspect packet contents, change firewall rules or assess whether a host is safe. See the repository for coverage and installation instructions.
