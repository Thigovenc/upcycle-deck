# Getting started (preview)

What works today: a live CPU widget and four buttons, from the agent on your PC to the panel on your phone.

> The connection is encrypted, and only devices you paired can see your data or press the buttons.

## 1. Build it

You need Rust (stable) and Node 22 with pnpm 10. For the phone app, Android Studio.

```bash
cd panel && pnpm install && pnpm build
cd ../agent/editor && pnpm install && pnpm build
cd ../desktop && cargo build --release
cd ../../android && ./gradlew assembleDebug   # app/build/outputs/apk/debug/app-debug.apk
```

## 2. Start the agent on the PC

From `agent/desktop`:

```bash
cargo run --release -- --lan --panel-dir ../../panel/dist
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

## Build your panel

In the editor's window you add, move and resize widgets on a phone that shows the real panel, create pages, and choose what each button does. **Save** (Ctrl+S) shows it on every open panel right away.

**Add page** starts from an empty page or from a ready one: **Shortcuts**, **Study**, **Work**, **Coding**, **Gaming**, **System** or **Wellness**. It is a normal page after that, so change what you like. Its buttons come without a shortcut: click each one to choose what it does.

### Buttons

Add a **Button**, click **New shortcut** and choose what it does: open a program, open a website or press **Keys**, such as Ctrl+Shift+M to mute yourself in a call.

The keys go to the window you are using on the PC, as if you had pressed them there. Good to know:

- Letters, digits, F1 to F24, the arrows and keys such as Enter work, alone or with Ctrl, Alt, Shift and Win. Punctuation doesn't.
- F13 to F24 are on almost no keyboard, so they are good for shortcuts you create in other programs, such as OBS.
- Windows doesn't let programs press Win+L or Ctrl+Alt+Delete. It also ignores the keys, without a warning, when the window you are using runs as administrator.
- On Linux it needs `xdotool`. With Wayland, only programs that still use X11 get the keys.

### System

A new configuration comes with a **System** page. If yours is older, add a page and then **Processor**, **Graphics card**, **Memory**, **Disks**, **Network** and **Ping**.

- **Processor:** on Linux it also shows the temperature. Windows only tells it to administrators.
- **Graphics card:** how busy it is, its memory and its temperature, as in the Task Manager. With more than one card, it shows the one with the most memory. On Linux it reads AMD cards, and NVIDIA ones through `nvidia-smi`.
- **Disks:** shows the free space of each one. The bar turns red when a disk is 90% full.
- **Network:** the large number is the download and the arrow is the upload, in bytes per second. Internet providers advertise bits: 100 Mbps is about 12 MB/s.
- **Ping:** how long 1.1.1.1, a public server of Cloudflare, takes to answer. The PC asks it every second while a phone is connected and a page has this widget. To stop it, remove the widget.

### Processes

A new configuration comes with a **Processes** page. If yours is older, add a page and then **Processes**.

It shows the five programs that use the most, with their share of the processor and their memory. A program with many processes, such as a browser, is one line.

To end programs from the phone, select the widget in the editor, turn on **Allow ending programs** and save. Then tap a program and confirm. It closes at once, so anything not saved in it is lost. Programs without a **×** can't be ended: they belong to the system, or Upcycle Deck depends on them.

Windows only tells administrators how much its protected processes use, such as the antivirus, so those don't show up.

### Media

A new configuration comes with a **Media** page. If yours is older, add a page and then **Media**.

It shows what the PC is playing, in a player or in the browser, with buttons to pause and to change songs, and the volume of the PC. With more than one player open, Windows chooses which one appears. Buttons the player doesn't offer, such as the next song in a live stream, stay off.

On Linux it needs `playerctl` for the player, and `wpctl`, which comes with PipeWire, for the volume. Covers that are on the web, as Spotify's are, don't show up there.

### Today

A new configuration comes with a **Today** page. If yours is older, add a page and then **Tasks** and **Calendar**.

- **Tasks:** click the widget in the editor and write your tasks on the right. They are saved right away, without the **Save** button. On the phone, tap a task to mark it as done, and again to take it back. Done tasks stay on the list until you remove them in the editor.
- **Calendar:** the month, with today marked. The arrows change the month, and tapping its name comes back. It uses the phone's own date, so check the phone's clock and time zone if the day is wrong. To show your events, connect a calendar as below. Days with events then have a dot, tapping one lists them, and the next event is at the bottom.

#### Connect a calendar

1. Copy the calendar's address in the **iCal** format. In Google Calendar, on a computer, open the settings of the calendar and copy the **Secret address in iCal format**. Other calendars that give an iCal (`.ics`) address work too.
2. In the editor, click the **Calendar** widget, paste the address on the right and choose **Connect**. It is saved right away.

Whoever has this address can read your calendar, so treat it like a password. Upcycle Deck keeps it in `calendar.json`, next to the configuration file, and phones only get the events. If it leaks, make a new one in the settings of your calendar.

The PC reads the calendar every 15 minutes, while a phone is connected and a page has the widget. The service itself can take hours to show a change at this address. It shows one calendar, from the month before to six months ahead, and can't change it.

### Pomodoro

A new configuration comes with a **Focus** page. If yours is older, click **Add page**, **Empty** and then **Pomodoro**.

Tap **Start** on the phone. When a focus session ends, the phone plays a sound and the break starts by itself; the next session waits for your tap. After four sessions comes a long break. Select the widget in the editor to change the minutes.

The timer runs on the PC, so it goes on if the phone disconnects. Quitting the agent clears it.

### Water and breaks

A new configuration comes with a **Wellness** page. If yours is older, add a page and then **Water** and **Breaks**.

- **Water:** choose the amount for the day in the editor. On the phone, tap morning, afternoon or evening once you drank that part; tap again to take it back. The marks are cleared at midnight.
- **Breaks:** the phone plays a sound when it is time to get up from the chair, every 60 minutes unless you change it. It waits until you tap **I got up** and then counts again. It also starts over when the PC wakes up from sleep.

### AI

A new configuration comes with an **AI** page. If yours is older, add a page and then **Claude Code**.

It shows the Claude Code sessions open on the PC, from the terminal or the desktop app, and for how long each one has been like that:

- **Needs you:** it stopped at a question or a permission. These come first.
- **Working:** it is doing what you asked.
- **Idle:** it finished and waits for the next message.

The PC reads the small files that Claude Code keeps for its open sessions, and never opens the conversations. The name of a session can be the start of its first message: rename it in Claude Code if you don't want that on the phone's screen. These files are not an official interface, so a new version of Claude Code can leave the list empty until Upcycle Deck is updated.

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

`cargo test` in `agent/core`, `pnpm test` in `panel`, `./gradlew testDebugUnitTest` in `android`. Run them before opening a pull request.
