# AEGIS Companion for Android

Open activity or audit JSON exported by AEGIS Desktop. The companion displays calendar bins, observed adapter totals, resource summaries and local audit outcomes. It requests access to one file through Android's system picker and retains the parsed report in memory. Application resources include no IP lookup, telemetry, account flow, or endpoint for remote access.

Build with Android SDK Platform 36, JDK 17 and Gradle 8.11.1. From this directory run `gradle :app:assembleDebug` and install the debug APK on a test device. The GitHub workflow builds the app, verifies the Android manifest, starts an emulator and exercises report decoding and activity startup. Debug signing keys can differ between machines. Use a securely managed release key before distributing a stable APK.

### Compatibility

Export JSON from desktop **Raporty / Reports** for activity or **Ochrona / Protection** for audit. The file picker accepts up to 256 KiB. Preserve source files on your own devices and close the report when done. Unsupported exports and incomplete files show an error. File selection covers a local or user-selected document provider. The app does not fetch reports or keep access after closing.

Live pairing, remote monitoring, iOS and multi-computer synchronization are separate future milestones. Their design needs authenticated sessions, revocation and tests around unauthorized data access.
