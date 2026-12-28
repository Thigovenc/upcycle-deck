# android

The Android app, written in Kotlin (Android 7.0 or newer), with no runtime libraries so it stays light on old phones.

The app asks for the agent's address once, then shows the panel full screen in a WebView, keeps the screen on and rotates without reloading. Back returns to the address screen.

The connection is always TLS. On the first one the app shows the certificate's fingerprint to compare with the PC, and from then on accepts only that certificate.

```
app/src/main/java/io/github/thigovenc/upcycledeck/
  MainActivity.kt     Address screen, panel WebView, full screen, lifecycle
  AgentAddress.kt     Turns what was typed into the agent's base address
  Fingerprint.kt      Writes a certificate's fingerprint the way the agent prints it
app/src/main/res/     Retro layout, drawables, launcher icon
```

Coming next: QR pairing, mDNS discovery and USB detection (Phase 2), with Jetpack Compose screens.

## Build

```bash
./gradlew assembleDebug        # app/build/outputs/apk/debug/app-debug.apk
./gradlew testDebugUnitTest
```

Requires JDK 17 and the Android SDK (Android Studio includes both). CI runs these tests on every push to `main` and every pull request.
