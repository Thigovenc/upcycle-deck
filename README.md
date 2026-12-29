<div align="center">

# ♻️ Upcycle Deck

**Give your old phone a second life.**
Turn that Android sitting in a drawer into a desk panel and a shortcut deck for your PC.

![Upcycle Deck demo](docs/assets/demo.gif)

`Android` · `Windows & Linux` · `No account, no login` · `Open source (MIT)`

</div>

---

> 🚧 **Early preview.** Phases 1 and 2 are done: a live CPU widget and deck buttons from your PC to your phone, over Wi‑Fi or a USB cable. The connection is encrypted and only devices you paired by QR code can use it. Phase 3 is under way.
>
> **Want to try it?** There is no installer yet: [Getting started](docs/GETTING-STARTED.md) shows how to build it, start it and pair your phone.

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
| 🖥️ **System** | CPU, GPU, temperatures, RAM, VRAM, disks, network, ping, top processes and volume |
| 🎵 **Media** | What's playing (Spotify, YouTube Music or any player), with cover art and controls |
| 🤖 **AI** | Your open Claude Code sessions and which ones need you; later, quota usage and reset times |
| ⏱️ **Focus** | The Pomodoro timer, on a page of its own |
| 📅 **Today** | To-do list, written on the PC and marked off on the phone, next to the month |
| 💧 **Wellness** | Your daily water goal, marked off in the morning, afternoon and evening, and reminders to get up from the chair |
| 🎛️ **Deck** | Buttons that open apps and websites, send keyboard shortcuts and control media |
| 🕐 **Desk** | Clock, date and the phone's own battery |

You build the pages however you like in a **visual editor on your PC**, with a live preview, and swipe between them on the phone. It works in **landscape and portrait**.

The look is **retro on purpose**: cream windows with colored title bars, thick outlines and hard shadows, like an old desktop OS. An old phone, dressed like an old computer.

And it's **themeable**: widgets only use design tokens, so switching themes changes the whole panel without touching a single widget. The MVP ships five themes: **Retro**, **Modern**, **Terminal**, **Minimal** and **E-ink** (high contrast, no animations, great for very old screens). Want your own? See the [theme guide](panel/src/themes/README.md).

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

1. Install the **agent** on your PC. It lives in the system tray, collects data and runs actions.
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
tools/      Helper scripts (for example, the one that renders the demo GIF)
```

## Roadmap

- [x] **Phase 1 · Proof of concept:** a live CPU widget and buttons that open apps and sites on the PC
- [x] **Phase 2 · Secure connection:** QR pairing, TLS, automatic network discovery and USB
- [x] **Phase 3 · Panel and editor:** pages you swipe between, Retro and Modern themes, visual editor with live preview, tray icon and pairing from the window
- [ ] **Phase 4 · MVP widgets** (in progress)
  - [x] Focus: Pomodoro
  - [x] Wellness: water and breaks
  - [x] System: processor, memory, disks, network and top processes
  - [x] System: graphics card with its temperature, and ping
  - [ ] System: temperature of the processor on Windows, which needs administrator rights
  - [x] Media: what is playing, its controls and the volume
  - [x] Today: to-do list and calendar
  - [x] Today: events from an online calendar
  - [x] Deck: keyboard shortcuts
  - [x] AI: open Claude Code sessions
  - [ ] AI: quota usage and reset times, and Codex
- [ ] **Phase 5 · Release** (in progress)
  - [x] Terminal, Minimal and E-ink themes, and the theme guide
  - [x] Page templates
  - [ ] Installers and APK in GitHub Releases

After the MVP: iOS, macOS, a theme editor, weather and integrations (OBS, Discord, Home Assistant).

## Inspiration and credits

Upcycle Deck is inspired by [PhoneBox](https://github.com/ersinkoc/phonebox) by Ersin Koç, also MIT licensed. Parts of the technical approach are adapted from it. See [NOTICE](NOTICE).

## License

[MIT](LICENSE)
