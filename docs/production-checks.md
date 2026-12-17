# AEGIS production checks

## Verified from GitHub runners

| Milestone | Evidence |
| --- | --- |
| Desktop collection and packaging | Windows and Ubuntu builds, native CPU and memory reads, real interface and TCP tests |
| Offline investigation | Chromium fixtures from a real runner, two supported window widths, country lookup and device topology |
| Export | Local aggregate and audit reports with parser validation |
| Private distribution | Per-asset SHA-256, source tag check and release record |

## Acceptance before a stable release

Check these on a clean Windows 11 account and Fedora KDE Wayland profile. Compare timings and log results against the same source tag.

1. Install and start the application. Check the tray and notifications with OS defaults, quiet hours, reduced motion and keyboard navigation. Verify optional history and details after upgrading from the current preview.
2. Run a 30-minute idle sample in Normal and Eco, followed by a representative game with a repeatable scene. Record whole-application CPU, memory, frame-time percentiles and baseline conditions. Keep profiles and measurement times comparable.
3. Review the memory threshold against private memory and total RSS. Record the platform and renderer. Decide whether the 150 MB target requires architectural work on that platform.
4. Sign and verify all release installers with an authorized production key. Preview and production channels need documented keys and a key-rotation procedure before enabling automatic update installation.
5. For a Flatpak build, verify process, adapter and socket visibility in the sandbox. Report unavailable host readings and test standard document handling. The package should not require host filesystem access to claim feature parity.

## Companion release acceptance

Confirm the Android test build opens desktop JSON on a physical Android device using the platform file picker. Record application version and report version. A production APK needs a maintained signing key. Live pairing needs a separately tested authenticated read-only channel and revocation path.
