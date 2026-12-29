# User guide

How to install Upcycle Deck, connect your phone and build your panel. Nothing here needs programming.

> There is nothing to download yet: the first version isn't published. Until then, [Getting started](GETTING-STARTED.md) shows how to build the installer and the app yourself.

- [Install it on the PC](#1-install-it-on-the-pc)
- [Install the app on the phone](#2-install-the-app-on-the-phone)
- [Pair the phone](#3-pair-the-phone)
- [Every day](#every-day)
- [Build your panel](#build-your-panel)
- [If something goes wrong](#if-something-goes-wrong)
- [Update or remove it](#update-or-remove-it)

You need a PC with Windows and a phone or tablet with Android 7 or newer, both on the same Wi‑Fi network. A USB cable works too.

## 1. Install it on the PC

1. Open `Upcycle Deck_…_x64-setup.exe` and follow the steps. It installs only for you and doesn't ask for an administrator.
2. Windows may warn about an unknown publisher, because the installer isn't signed. Continue only if you built it yourself or got it from this project's page on GitHub: **More info**, then **Run anyway**.
3. Open **Upcycle Deck** from the Start menu.
4. When the firewall asks, allow access on **private networks** only.

The window opens with a QR code for your phone.

## 2. Install the app on the phone

1. Copy the `.apk` file to the phone, for example over the USB cable, and tap it in the phone's file manager.
2. Android asks for permission to install apps from there. Allow it; you can take it back afterwards.
3. On an old phone, update **Android System WebView** in the Play Store too. The panel is drawn by it.

## 3. Pair the phone

1. On the PC, click **Phones** if the QR code isn't showing, and then **Pair a phone**. Each code works once, for 5 minutes.
2. On the phone, open **Upcycle Deck**, tap **Scan the QR code** and point the camera at the PC.

The panel opens full screen. Next time it opens by itself, even if the PC got another address on the network.

**No camera?** On the PC, open **No camera? Type it**. Type the address and the code on the phone and tap **Connect**. The phone then shows a long code: tap **It's the same** only if every character matches the one on the PC.

### Over a USB cable instead of Wi‑Fi

You need `adb` on the PC, a tool from Android. Get the [platform-tools](https://developer.android.com/tools/releases/platform-tools) and add their folder to your `PATH`, or install Android Studio. Then restart Upcycle Deck.

1. Turn on **USB debugging** on the phone, in the developer options, plug it in and accept the question on its screen.
2. Pair as above. If the phone has no Wi‑Fi, type the address `127.0.0.1:8765` and the code, instead of reading the QR code.

A paired phone uses the cable when it opens with one plugged in, and goes back to Wi‑Fi when you unplug it.

## Every day

- **Change pages** by swiping sideways or tapping the dots at the bottom.
- **Closing the window** on the PC only hides it, so the phone stays connected. The icon next to the clock opens it again. To stop everything, right-click the icon and choose **Quit**.
- **After restarting the PC**, open Upcycle Deck again. To have it start with Windows, press Win+R, type `shell:startup` and put a shortcut to it in the folder that opens.
- **To leave the panel** on the phone, press **Back**. With gesture navigation, swipe up from the bottom first: until then, swipes from the sides change pages.
- **The screen stays on** while the panel is open, so keep the phone plugged in.

## Build your panel

The first start brings ready pages: main, system, processes, media, today, focus, wellness and AI. Everything is changed on the PC.

In the editor's window you add, move and resize widgets on a phone that shows the real panel, create pages, and choose what each button does. **Save** (Ctrl+S) shows it on every open panel right away.

**Add page** starts from an empty page or from a ready one: **Shortcuts**, **Study**, **Work**, **Coding**, **Gaming**, **System** or **Wellness**. It is a normal page after that, so change what you like. Its buttons come without a shortcut: click each one to choose what it does.

**Theme**, at the top, changes the look of the whole panel: **Retro**, **Modern**, **Terminal**, **Minimal** or **E-ink**, which has no animations and suits very old screens.

### Buttons

Add a **Button**, click **New shortcut** and choose what it does: open a program, open a website or press **Keys**, such as Ctrl+Shift+M to mute yourself in a call.

The keys go to the window you are using on the PC, as if you had pressed them there. Good to know:

- Letters, digits, F1 to F24, the arrows and keys such as Enter work, alone or with Ctrl, Alt, Shift and Win. Punctuation doesn't.
- F13 to F24 are on almost no keyboard, so they are good for shortcuts you create in other programs, such as OBS.
- Windows doesn't let programs press Win+L or Ctrl+Alt+Delete. It also ignores the keys, without a warning, when the window you are using runs as administrator.
- On Linux it needs `xdotool`. With Wayland, only programs that still use X11 get the keys.

### System

- **Processor:** on Linux it also shows the temperature. Windows only tells it to administrators.
- **Graphics card:** how busy it is, its memory and its temperature, as in the Task Manager. With more than one card, it shows the one with the most memory. On Linux it reads AMD cards, and NVIDIA ones through `nvidia-smi`.
- **Disks:** shows the free space of each one. The bar turns red when a disk is 90% full.
- **Network:** the large number is the download and the arrow is the upload, in bytes per second. Internet providers advertise bits: 100 Mbps is about 12 MB/s.
- **Ping:** how long 1.1.1.1, a public server of Cloudflare, takes to answer. The PC asks it every second while a phone is connected and a page has this widget. To stop it, remove the widget.

### Processes

It shows the five programs that use the most, with their share of the processor and their memory. A program with many processes, such as a browser, is one line.

To end programs from the phone, select the widget in the editor, turn on **Allow ending programs** and save. Then tap a program and confirm. It closes at once, so anything not saved in it is lost. Programs without a **×** can't be ended: they belong to the system, or Upcycle Deck depends on them.

Windows only tells administrators how much its protected processes use, such as the antivirus, so those don't show up.

### Media

It shows what the PC is playing, in a player or in the browser, with buttons to pause and to change songs, and the volume of the PC. With more than one player open, Windows chooses which one appears. Buttons the player doesn't offer, such as the next song in a live stream, stay off.

On Linux it needs `playerctl` for the player, and `wpctl`, which comes with PipeWire, for the volume. Covers that are on the web, as Spotify's are, don't show up there.

### Today

- **Tasks:** click the widget in the editor and write your tasks on the right. They are saved right away, without the **Save** button. On the phone, tap a task to mark it as done, and again to take it back. Done tasks stay on the list until you remove them in the editor.
- **Calendar:** the month, with today marked. The arrows change the month, and tapping its name comes back. It uses the phone's own date, so check the phone's clock and time zone if the day is wrong. To show your events, connect a calendar as below. Days with events then have a dot, tapping one lists them, and the next event is at the bottom.

#### Connect a calendar

1. Copy the calendar's address in the **iCal** format. In Google Calendar, on a computer, open the settings of the calendar and copy the **Secret address in iCal format**. Other calendars that give an iCal (`.ics`) address work too.
2. In the editor, click the **Calendar** widget, paste the address on the right and choose **Connect**. It is saved right away.

Whoever has this address can read your calendar, so treat it like a password. Upcycle Deck keeps it in `calendar.json`, next to the configuration file, and phones only get the events. If it leaks, make a new one in the settings of your calendar.

The PC reads the calendar every 15 minutes, while a phone is connected and a page has the widget. The service itself can take hours to show a change at this address. It shows one calendar, from the month before to six months ahead, and can't change it.

### Pomodoro

Tap **Start** on the phone. When a focus session ends, the phone plays a sound and the break starts by itself; the next session waits for your tap. After four sessions comes a long break. Select the widget in the editor to change the minutes.

The timer runs on the PC, so it goes on if the phone disconnects. Quitting Upcycle Deck clears it.

### Water and breaks

- **Water:** choose the amount for the day in the editor. On the phone, tap morning, afternoon or evening once you drank that part; tap again to take it back. The marks are cleared at midnight.
- **Breaks:** the phone plays a sound when it is time to get up from the chair, every 60 minutes unless you change it. It waits until you tap **I got up** and then counts again. It also starts over when the PC wakes up from sleep.

### AI

It shows the Claude Code sessions open on the PC, from the terminal or the desktop app, and for how long each one has been like that:

- **Needs you:** it stopped at a question or a permission. These come first.
- **Working:** it is doing what you asked.
- **Idle:** it finished and waits for the next message.

The PC reads the small files that Claude Code keeps for its open sessions, and never opens the conversations. The name of a session can be the start of its first message: rename it in Claude Code if you don't want that on the phone's screen. These files are not an official interface, so a new version of Claude Code can leave the list empty until Upcycle Deck is updated.

## If something goes wrong

| What you see | What to do |
| --- | --- |
| The phone stays on **Looking for your PC…** | Check that Upcycle Deck is open on the PC (the icon next to the clock) and that both are on the same Wi‑Fi. |
| It still doesn't find it | See if the firewall is blocking it: in Windows, **Allow an app through the firewall**, Upcycle Deck, **Private**. The Wi‑Fi has to be set as a private network. Guest networks often keep devices apart, so use the main one. |
| The PC changed address and the phone doesn't notice | Tap **Pair again** and read a new QR code. |
| **The PC refused this code** | The code was used or expired. On the PC, click **Phones** and **Pair a phone** for another. |
| **This isn't the PC you paired with** | Expected if you changed PCs or deleted the configuration: pair again. If you did neither, don't continue on that network. |
| The panel is blank or looks broken | Close the app and open it again. If it goes on, update **Android System WebView**. |
| A message says it **could not listen** when starting | Another program is using port 8765. Close it, or restart the PC. |
| A button does nothing | Select it in the editor and check its shortcut. Keys don't reach a program that runs as administrator. |

## Update or remove it

- **Update:** choose **Quit** on the icon next to the clock and run the new installer over the old one. On the phone, install the new `.apk` over the app. Your pages and paired phones are kept.
- **Remove a phone:** on the PC, click **Phones** and then **Remove** next to it. It loses access right away.
- **Remove it from the PC:** uninstall it in the Windows settings. Your pages, tasks, paired phones and calendar address stay in `%APPDATA%\upcycle-deck`: delete that folder too if you don't want to keep them.
