<div align="center">

# ♻️ Upcycle Deck

**Give your old phone a second life.**
Turn that Android sitting in a drawer into a desk panel and a shortcut deck for your PC.

![Upcycle Deck demo](docs/assets/demo.gif)

`Android` · `Windows & Linux` · `No account, no login` · `Open source (MIT)`

</div>

---

> ✅ **It works.** Version 0.1.1 runs on Windows with a real Android phone, over Wi‑Fi or a USB cable. The connection is encrypted and only devices you paired can use it. It wasn't tried on Linux yet.
>
> **Want to use it?** Follow the [tutorial](#tutorial). The download isn't published yet, so for now you build it yourself.

## See it

**On the PC**, you build the pages: add widgets, drag them into place, choose what each button does and save.

![The editor on the PC: a new page gets a processor chart and a button that mutes the microphone](docs/assets/pc.gif)

**On the phone**, you use them: swipe between pages and tap.

![The panel on the phone: a button opens a program, then the system, music, tasks, Pomodoro and water pages](docs/assets/phone.gif)

These are the real screens, with made-up data.

## Why "upcycle"?

*Upcycling* means reusing an old object by giving it a new, more useful purpose instead of throwing it away.

Almost everyone has an old phone in a drawer: the battery no longer lasts the day and the system feels slow, but the screen still works perfectly. Upcycle Deck gives that device a second purpose. Plugged in, on a stand next to your monitor, it becomes:

- a **monitoring panel** for your computer;
- a **shortcut deck**, like a Stream Deck, without buying anything;
- a **focus corner**, with a Pomodoro timer, your day at a glance and reminders to drink water and stand up.

Less e-waste, more use out of what you already own.

## What it does

| Page | What it shows |
| --- | --- |
| 🖥️ **System** | Processor, graphics card with its memory and temperature, RAM, disks, network, ping and the programs that use the most |
| 🎵 **Media** | What's playing (Spotify, YouTube Music or any player), with cover art, controls and the PC's volume |
| 🤖 **AI** | Your open Claude Code sessions and which ones need you |
| ⏱️ **Focus** | The Pomodoro timer, on a page of its own |
| 📅 **Today** | To-do list, written on the PC and marked off on the phone, next to a calendar with your events from Google Calendar or any iCal address |
| 💧 **Wellness** | Your daily water goal, marked off in the morning, afternoon and evening, and reminders to get up from the chair |
| 🎛️ **Deck** | Buttons that open apps and websites and send keyboard shortcuts |

You build the pages however you like in a **visual editor on your PC**, with a live preview, starting from an empty page or from a ready one, and swipe between them on the phone. It works in **landscape and portrait**.

The look is **retro on purpose**: cream windows with colored title bars, thick outlines and hard shadows, like an old desktop OS. An old phone, dressed like an old computer.

## Themes

Choose one in the editor and the whole panel changes at once.

| Retro | Modern |
| :---: | :---: |
| ![Retro theme](docs/assets/theme-retro.png) | ![Modern theme](docs/assets/theme-modern.png) |
| **Terminal** | **Minimal** |
| ![Terminal theme](docs/assets/theme-terminal.png) | ![Minimal theme](docs/assets/theme-minimal.png) |
| **E-ink**: high contrast, no animations | |
| ![E-ink theme](docs/assets/theme-eink.png) | Want your own? See the [theme guide](panel/src/themes/README.md). |

## Tutorial

You need a Windows PC and a phone or tablet with Android 7 or newer, on the same Wi‑Fi. To build it: [Git](https://git-scm.com), [Rust](https://rustup.rs) (accept the Visual Studio tools it asks for), [Node 22](https://nodejs.org) with pnpm 10 (`npm install -g pnpm@10`) and [Android Studio](https://developer.android.com/studio).

### 1. Build it

In PowerShell:

```powershell
git clone https://github.com/Thigovenc/upcycle-deck.git
cd upcycle-deck
pnpm --dir panel install
pnpm --dir panel build
pnpm --dir agent/editor install
pnpm --dir agent/editor build
cd agent/desktop
npx @tauri-apps/cli@2 build
```

The installer is in `agent/desktop/target/release/bundle/nsis`. The first build takes several minutes.

For the phone, open the `android` folder in Android Studio and choose **Build**, then the option that builds an APK. It is in `android/app/build/outputs/apk/debug/app-debug.apk`.

### 2. Install it on the PC

1. Open the installer and follow the steps. Windows may warn about an unknown publisher, because it isn't signed: **More info**, then **Run anyway**.
2. Open **Upcycle Deck** from the Start menu.
3. When the firewall asks, allow **private networks** only.

### 3. Connect the phone

1. Copy the APK to the phone, tap it and allow the installation.
2. On the PC, click **Phones** and then **Pair a phone**. A QR code appears.
3. On the phone, open **Upcycle Deck**, tap **Scan the QR code** and point the camera at it.

The panel opens full screen, and next time it connects by itself.

### 4. Use it

- **Change pages** on the phone by swiping or tapping the dots.
- **Create a page** on the PC with **Add page**: an empty one, or a ready one such as Study, Work or Gaming.
- **Add widgets** from the list on the left. Drag one to move it, or its corner to resize it.
- **Make a shortcut:** add a **Button**, click **New shortcut** and choose a program, a website or keys.
- **Change the theme** at the top, and click **Save**. The phone changes right away.
- **Close the window** whenever you like: it keeps running next to the clock. To stop it, right-click its icon and choose **Quit**.

The [user guide](docs/USER-GUIDE.md) has the rest: every widget, connecting a calendar, the USB cable and what to do when something goes wrong. To run it without installing, see [Getting started](docs/GETTING-STARTED.md).

## How it works

```mermaid
flowchart LR
    subgraph PC["💻 PC (Windows or Linux)"]
        E["Visual editor"] --> A["Upcycle Deck agent"]
        S["System data<br/>media, AI, calendar"] --> A
    end
    subgraph Phone["📱 Old phone (Android)"]
        P["Panel"]
    end
    A -- "layout + live data" --> P
    P -- "button tap" --> A
```

1. Start the **agent** on your PC. It lives in the system tray, collects data and runs actions.
2. Install the **app** on your old phone and **scan the QR code** shown on the PC. No account, no login.
3. The phone connects over the **same Wi‑Fi network** or a **USB cable**, always encrypted.
4. Everything is configured on the PC. The phone only shows the panel and sends taps.

## Tech stack

| Part | Technology |
| --- | --- |
| PC agent | Rust + [Tauri 2](https://tauri.app), `axum` server, hexagonal architecture |
| Visual editor | React + TypeScript |
| Panel and widgets | TypeScript (the same code runs in the editor and on the phone) |
| Phone app | Kotlin + WebView, Android 7 or newer |

## Repository layout

```
agent/      PC agent (Rust), its window (Tauri) and the visual editor (React)
panel/      Web panel and widgets, one widget per folder
android/    Android app (Kotlin)
protocol/   Messages exchanged between the PC and the phone
docs/       Documentation and project decisions
tools/      Helper scripts (signing the APK, and the pictures of this page)
```

## Roadmap

- [x] **Phase 1 · Proof of concept:** a live CPU widget and buttons that open apps and sites on the PC
- [x] **Phase 2 · Secure connection:** QR pairing, TLS, automatic network discovery and USB
- [x] **Phase 3 · Panel and editor:** pages you swipe between, Retro and Modern themes, visual editor with live preview, tray icon and pairing from the window
- [x] **Phase 4 · MVP widgets**
  - [x] Focus: Pomodoro
  - [x] Wellness: water and breaks
  - [x] System: processor, memory, disks, network and top processes
  - [x] System: graphics card with its temperature, and ping
  - [x] Media: what is playing, its controls and the volume
  - [x] Today: to-do list and calendar
  - [x] Today: events from an online calendar
  - [x] Deck: keyboard shortcuts
  - [x] AI: open Claude Code sessions
- [ ] **Phase 5 · Release:** only the download is missing
  - [x] Terminal, Minimal and E-ink themes, and the theme guide
  - [x] Page templates
  - [x] Windows installer and APK, tried on a real phone
  - [x] User guide
  - [ ] First version in GitHub Releases

Later: AI quota usage and Codex, the processor's temperature on Windows (it needs administrator rights), a page with the clock and the phone's battery, iOS, macOS, a theme editor, weather and integrations (OBS, Discord, Home Assistant).

## Inspiration and credits

Upcycle Deck is inspired by [PhoneBox](https://github.com/ersinkoc/phonebox) by Ersin Koç, also MIT licensed. Parts of the technical approach are adapted from it. See [NOTICE](NOTICE).

## License

[MIT](LICENSE)
