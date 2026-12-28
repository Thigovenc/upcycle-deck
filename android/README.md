# android

The Android app, written in Kotlin (Android 7.0 or newer), with no runtime libraries so it stays light on old phones.

Phase 1: the app asks for the agent's address once, then shows the panel full screen in a WebView, keeps the screen on and rotates without reloading. Back returns to the address screen.

```
app/src/main/java/io/github/thigovenc/upcycledeck/
  MainActivity.kt     Address screen, panel WebView, full screen, lifecycle
  AgentAddress.kt     Turns what was typed into the agent's base address
app/src/main/res/     Retro layout, drawables, launcher icon
```

Coming next: QR pairing, TLS with a pinned certificate, mDNS discovery and USB detection (Phase 2), with Jetpack Compose screens.

## Build

```bash
./gradlew assembleDebug        # app/build/outputs/apk/debug/app-debug.apk
./gradlew testDebugUnitTest
```

Requires JDK 17 and the Android SDK (Android Studio includes both). GitHub Actions builds the APK on every push.
