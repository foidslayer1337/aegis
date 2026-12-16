# Private desktop previews

The owner has opted into publishing future AEGIS previews after successful tests in the private `foidslayer1337/aegis` repository. A release consists of a version tag, a private prerelease, Windows setup and standalone executables, an x86_64 RPM and AppImage, and `SHA256SUMS.txt`. Preserve previous releases. Public distribution, changes to repository visibility or app permissions, and deleting existing releases are outside this scope.

## Release checks

1. Confirm the repository is private. Keep normal Desktop runs read-only. Verify the exact source SHA has a successful Desktop push run with both native jobs passing, including startup and packaging.
2. Build from the tested SHA with locked dependencies. Use temporary `contents: write` only for the tag, private release and attached assets. Keep release credentials out of application commands. No automatic source commits or code formatting by the release pipeline.
3. Attach packages to a draft only after the respective platform passes. Compare local SHA-256 digests with GitHub’s upload results. Require four nonempty packages and verify the checksum file before publishing.
4. Publish as a prerelease on the tested SHA and verify the tag, download names and previous releases. Retire the version-specific release workflow and record results in the stage report. Keep the standard Desktop workflow read-only.
5. If any gate fails, investigate before publishing. Report the outstanding issue, preserve the previous release and repeat tests for any changed source.
