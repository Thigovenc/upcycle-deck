# Getting started (Phase 1 preview)

Phase 1 proves the whole path works: a live CPU widget and four buttons, from the agent on your PC to the panel on your phone.

> ⚠️ **Preview only.** There is no pairing or encryption yet (that's Phase 2). Only use Wi‑Fi mode on a network you trust, such as your home network.

## 1. Build it

You need Rust (stable) and Node 22 with pnpm 10. For the phone app, Android Studio.

```bash
cd panel && pnpm install && pnpm build
cd ../agent/core && cargo build --release
cd ../../android && ./gradlew assembleDebug   # app/build/outputs/apk/debug/app-debug.apk
```

## 2. Start the agent on the PC

From `agent/core`:

```bash
cargo run --release -- --lan --panel-dir ../../panel/dist
```

It prints the address the phone should use, for example `http://192.168.0.10:8765`.

- **Windows:** when the firewall asks, allow access on **private networks** only.
- Open `http://127.0.0.1:8765/panel/` on the PC to see the panel in a browser.

## 3. Open the panel on the phone

1. Install the app: run it from Android Studio with the phone plugged in, or copy `app-debug.apk` to the phone and install it.
2. Open **Upcycle Deck** and type the address the agent printed.
3. Tap **Connect**. The panel opens full screen and stays on.

Press **Back** to change the address.

> Android 7 or newer. On old phones, update **Android System WebView** from the Play Store if the panel looks broken.

### Over a USB cable instead of Wi‑Fi

1. Turn on **USB debugging** on the phone (Developer options) and plug it in.
2. On the PC, start the agent **without** `--lan` and run `adb reverse tcp:8765 tcp:8765`.
3. In the app, connect to `127.0.0.1:8765`.

## Change the buttons

On first start the agent writes its configuration to:

- Windows: `%APPDATA%\upcycle-deck\config.json`
- Linux: `~/.config/upcycle-deck/config.json`

Edit the `actions` list and restart the agent. Two kinds exist in Phase 1:

```json
{ "id": "files", "label": "Files", "icon": "folder", "type": "app", "command": "explorer.exe" },
{ "id": "twitch", "label": "Twitch", "icon": "globe", "type": "url", "url": "https://twitch.tv" }
```

Icons: `folder`, `chart`, `calculator`, `globe`, `terminal`, `play`. The phone only ever sends an action's `id`; the command itself never leaves the PC. The visual editor replaces this file editing in Phase 3.

## Tests

`cargo test` in `agent/core`, `pnpm test` in `panel`, `./gradlew testDebugUnitTest` in `android`. CI runs all of them on every push and pull request.
