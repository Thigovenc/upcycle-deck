# Getting started

How to build Upcycle Deck and run it from the source. To install and use it, see the [user guide](USER-GUIDE.md).

> The connection is encrypted, and only devices you paired can see your data or press the buttons.

## 1. Build it

You need Rust (stable) and Node 22 with pnpm 10. For the phone app, Android Studio.

```bash
cd panel && pnpm install && pnpm build
cd ../agent/editor && pnpm install && pnpm build
cd ../desktop && cargo build
cd ../../android && ./gradlew assembleDebug   # app/build/outputs/apk/debug/app-debug.apk
```

For the installer and the signed APK, see [agent](../agent/README.md#windows-installer) and [android](../android/README.md#apk-to-install).

## 2. Start the agent on the PC

From `agent/desktop`:

```bash
cargo run -- --lan --panel-dir ../../panel/dist
```

This opens Upcycle Deck's window. Closing it only hides it: the agent keeps running next to the clock, so your phone stays connected. Click the icon there to open the window again. To stop the agent, right-click the icon and choose **Quit**, or press Ctrl+C in the terminal.

> On Linux, Tauri needs [a few system packages](https://tauri.app/start/prerequisites/#linux). To run without a window, use the same command from `agent/core` and see [Without a window](#without-a-window).

On the first start the window shows a QR code. Later, click **Phones** and then **Pair a phone** for a new one. Each code works once, for 5 minutes.

- **Windows:** when the firewall asks, allow access on **private networks** only.
- To see the panel in a browser on the PC, press **Enter** in the terminal and open the link it shows. It pairs that browser. The browser warns about the certificate because the agent signs its own; on this address it is safe to continue.

## 3. Pair the phone

1. Install the app: run it from Android Studio with the phone plugged in, or copy `app-debug.apk` to the phone and install it.
2. Open **Upcycle Deck**, tap **Scan the QR code** and point the camera at the agent's window.
3. The panel opens full screen and stays on. Next time it opens by itself, even if the PC got another address on the network.

**No camera?** Type the address and the pairing code shown under **No camera? Type it** and tap **Connect**. The app then shows the PC's identity: continue only if it is the same as the one in the agent's window.

Press **Back** to return to the pairing screen. If your phone uses gestures instead of a Back button, swipe up from the bottom first: until then, swipes from the sides change pages.

**Stuck on "Looking for your PC…"?** Check that the agent is running with `--lan` and that both are on the same network. Some routers, mostly on guest networks, keep devices from finding each other. The phone then only finds the PC at its last address: if that changed, tap **Pair again**.

### Remove a device

In the window, click **Phones** and then **Remove** next to the device. It loses access right away.

> Android 7 or newer. On old phones, update **Android System WebView** from the Play Store if the panel looks broken.

### Over a USB cable instead of Wi‑Fi

You need `adb` on the PC. Android Studio installs it; without it, get Android's [platform-tools](https://developer.android.com/tools/releases/platform-tools) and add the folder to your `PATH`.

1. Turn on **USB debugging** on the phone (Developer options), plug it in and accept the question on its screen.
2. Start the agent. It finds the phone and sets up the cable by itself.
3. Pair as above. Without `--lan` the QR code already carries the cable's address. With `--lan` it carries the Wi‑Fi one; if the phone has no Wi‑Fi, type `127.0.0.1:8765` and the code.

A paired phone uses the cable when it opens with one plugged in, and goes back to Wi‑Fi when you unplug it (if the agent runs with `--lan`).

## Use it

The [user guide](USER-GUIDE.md) explains the editor, every widget and what to do when something goes wrong.

## Without a window

In the terminal, type:

- **Enter** to show a QR code.
- `devices` to list the paired devices, and `forget 1` to remove the first one.
- `theme` to list the themes, and `theme modern` to use one.

The rest is in the configuration file.

### Change the buttons

On first start the agent writes its configuration to:

- Windows: `%APPDATA%\upcycle-deck\config.json`
- Linux: `~/.config/upcycle-deck/config.json`

Edit the `actions` list and restart the agent. Three kinds exist today:

```json
{ "id": "files", "label": "Files", "icon": "folder", "type": "app", "command": "explorer.exe" },
{ "id": "twitch", "label": "Twitch", "icon": "globe", "type": "url", "url": "https://twitch.tv" },
{ "id": "mute", "label": "Mute", "icon": "mic", "type": "keys", "keys": "Ctrl+Shift+M" }
```

Icons: `folder`, `chart`, `calculator`, `globe`, `terminal`, `play`, `keyboard`, `mic`. The phone only ever sends an action's `id`; the command or the keys never leave the PC. The visual editor writes this same file.

### Add pages

Swipe sideways to change pages, or tap the dots at the bottom. To add one, put another entry in the `pages` list of the same file and restart the agent:

```json
{
  "name": "Media",
  "widgets": [
    { "widget": "button", "x": 0, "y": 0, "w": 1, "h": 1, "options": { "action": "files" } },
    { "widget": "cpu", "x": 2, "y": 0, "w": 2, "h": 2 }
  ]
}
```

`x` and `y` are the widget's column and row, counted from 0, and `w` and `h` its size in cells. The grid has 4 columns and 2 rows. In portrait the widgets are stacked in the order of the list.

## Tests

They stay apart from the code, in the `tests` folder of each part: `agent/core/tests`, `agent/editor/tests` and `panel/tests`, with the same folders as `src`. In `android`, Gradle's own place for them is `app/src/test`.

`cargo test` in `agent/core`, `pnpm test` in `panel` and `agent/editor`, `./gradlew testDebugUnitTest` in `android`. Run them before opening a pull request.
