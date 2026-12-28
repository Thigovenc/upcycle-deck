# android

The Android app, written in Kotlin (Android 7.0 or newer).

The app is a native shell that handles QR pairing, the connection to the PC (Wi‑Fi or USB, over TLS), keeping the screen on, orientation and battery. The panel itself is shown in a WebView.

```
ui/        Jetpack Compose screens (welcome, QR scan, paired PCs, settings)
panel/     Panel WebView and the JavaScript ↔ Kotlin bridge
data/      Connection and pairing repositories
network/   OkHttp, WebSocket, pinned TLS, mDNS discovery
device/    Battery, keep-screen-on, immersive mode
```

🚧 No code yet: work starts in Phase 1.
