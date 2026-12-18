# Private desktop previews

The owner has opted into publishing future AEGIS previews after successful tests in the private `foidslayer1337/aegis` repository. A release consists of a version tag, a private prerelease, Windows setup and standalone executables, an x86_64 RPM and AppImage, and `SHA256SUMS.txt`. Preserve previous releases. Public distribution, changes to repository visibility or app permissions, and deleting existing releases are outside this scope.

## Release checks

1. Confirm the repository is private. Keep normal Desktop runs read-only. Verify the exact source SHA has a successful Desktop push run with both native jobs passing, including startup and packaging.
2. Build from the tested SHA with locked dependencies. Use temporary `contents: write` only for the tag, private release and attached assets. Keep release credentials out of application commands. No automatic source commits or code formatting by the release pipeline.
3. Attach packages to a draft only after the respective platform passes. Compare local SHA-256 digests with GitHub’s upload results. Require four nonempty packages and verify the checksum file before publishing.
4. Publish as a prerelease on the tested SHA and verify the tag, download names and previous releases. Retire the version-specific release workflow and record results in the stage report. Keep the standard Desktop workflow read-only.
5. If any gate fails, investigate before publishing. Report the outstanding issue, preserve the previous release and repeat tests for any changed source.

## Signed update rehearsal

Desktop CI exercises the Tauri signing format on copies of the Windows x64 NSIS setup and Linux x86_64 AppImage, under their final asset names. Each job creates disposable keys in a temporary directory, signs the copy with the build version, and verifies the signed bytes, version, and filename. The test rejects a missing signature, a changed package, rewritten signature metadata, a different public key, and mismatched version or filename. The temporary directory is removed at exit. Successful manual runs and same-repository pull requests upload standard packages with their SHA-256 files as private Actions artifacts for ten days.

Run the rehearsal locally after building a package. Use the actual path to your package.

```sh
python scripts/update_signing_smoke.py path/to/AEGIS-0.10.0-linux-x86_64.AppImage
```

The verifier can also check an artifact with a detached Tauri `.sig` at the adjacent path. Provide the expected version and the Tauri public verification key through a trusted channel independent of the package download.

```sh
cargo run --release --locked --manifest-path scripts/update-verify/Cargo.toml -- 0.10.0 trusted.key.pub path/to/AEGIS-0.10.0-linux-x86_64.AppImage
```

Keep the signed filename when moving or downloading the package. This workflow checks package authenticity against the supplied key. It uses no production keys and publishes no signing metadata. Signed installation inside AEGIS still requires an owner-managed key and documented rotation, authenticated delivery of the version feed and packages for the private repository, and upgrade tests on Windows and Linux. RPM and portable distributions continue through their existing installation paths. Native OS signing for Windows installers is a separate release requirement.
