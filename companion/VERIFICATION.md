# AEGIS Companion · Android preview

Android built the application and its instrumentation APK. The manifest check confirmed the absence of internet and broad storage permissions. The emulator started AEGIS and tested aggregate and audit parsing, known schema versions, invalid input and the input limit.

[Android test run](https://github.com/foidslayer1337/aegis/actions/runs/49933133098) · [Tested code](https://github.com/foidslayer1337/aegis/tree/66b00670c377fd55429828d166028941ab5e0a71/companion)

The app displays Desktop report files selected through Android's document picker. Live pairing and physical device testing are still open. Debug packages use a temporary signing key.

The follow-up commit bounds JSON nesting before passing external data to Android's parser and includes a regression test for deeply nested data. It requires another successful emulator run before publishing.
