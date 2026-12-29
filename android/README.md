# android

The Android app, written in Kotlin (Android 7.0 or newer), with a single runtime library (ZXing, which reads QR codes without Google services) so it stays light on old phones.

The app pairs with the agent once, by QR code or by typing the address and code, then shows the panel full screen in a WebView, keeps the screen on and rotates without reloading. Back returns to the pairing screen. Swipes from the edges change pages; with gesture navigation, swipe up from the bottom before going back. When the PC stops answering, the app looks for it on the USB cable, at its last address and on the network, and reopens the panel by itself.

The connection is always TLS. The QR code carries the fingerprint of the PC's certificate; when typing, the app shows it to compare with the PC. The pairing code and the device's key are only sent after the certificate was checked.

```
app/src/main/java/io/github/thigovenc/upcycledeck/
  MainActivity.kt     Pairing screen, panel WebView, full screen, lifecycle
  ScanActivity.kt     Camera screen that looks for the QR code
  QrDecoder.kt        Finds a QR code in a camera frame
  PairingLink.kt      Reads what the QR code says
  AgentFinder.kt      Finds the paired PC again, wherever its address is now
  AgentAddress.kt     Turns what was typed into the agent's base address
  Fingerprint.kt      Writes a certificate's fingerprint the way the agent prints it
app/src/main/res/     Retro layout, drawables, launcher icon
```

## Build

```bash
./gradlew assembleDebug        # app/build/outputs/apk/debug/app-debug.apk
./gradlew testDebugUnitTest
```

### APK to install

```powershell
./gradlew assembleRelease
powershell -ExecutionPolicy Bypass -File ../tools/sign-apk.ps1   # app/build/outputs/apk/release/upcycle-deck.apk
```

The script asks for the password of the key, and creates the key the first time, in your user folder. Back up the file and the password outside the repository: without both, a new version can't be installed over the old one. A phone with `app-debug.apk` has to uninstall it first, and pair again.

Requires JDK 17 and the Android SDK (Android Studio includes both).
