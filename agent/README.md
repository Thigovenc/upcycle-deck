# agent

The agent that runs on the PC (Windows and Linux), written in Rust.

- Collects system data and publishes it on an in-process event bus (processor, memory, disks, network and top processes).
- Runs the actions behind the deck buttons (open a program, open a website, press a keyboard shortcut).
- Ends programs from the phone, only if the person allows it on the PC. Never the ones the system needs.
- Keeps the to-do list, which is written in its window and marked off on a phone.
- Shows what is playing on the PC and controls it, and the volume.
- Lives next to the clock (tray icon), so phones stay connected with the window closed.
- Keeps the Pomodoro, the water marked today and the reminder to get up, so they go on while a phone is away.
- Pairs devices with a one-time QR code and refuses any other.
- Connects phones plugged in with USB debugging on.
- Announces its address on the local network, so paired phones find it again.
- Has a visual editor, in a window on the PC, to build the pages.
- Stores the configuration and serves the panel and the API (REST + WebSocket) to the phone.

## Layout

```
desktop/              The agent with its window and tray icon (Tauri). `commands.rs` lists all the window can ask for
editor/               What that window shows (React): the visual editor and pairing. The preview is the real panel, in a frame
core/                 The agent itself (library + `upcycle-agent` binary, for the terminal only)
  src/
    domain/           Action, Keys, Layout, AgentConfig, Pomodoro, WaterDay, BreakTimer, CpuSnapshot and the other readings, PairedDevice: rules, no I/O
    ports.rs          Traits the application depends on (StatsSource, ProcessControl, MediaControl, ActionRunner, ConfigRepository, DeviceRepository, WaterRepository, TaskRepository)
    application/      Use cases: run an action, collect readings, pair devices, change the configuration, run the Pomodoro, water and breaks, keep the tasks
    adapters/         sysinfo readings, graphics card, ping, Claude Code sessions, online calendar (iCal), player and volume, system action runner, keyboard, JSON config, device, water and task files, TLS certificate, mDNS announcement, USB cable (adb)
    bus.rs            Event topics (stats.cpu, stats.memory, stats.disks, stats.network, stats.gpu, stats.ping, stats.processes, ai.sessions, theme, layout, pomodoro, water, breaks, media, tasks, calendar)
    api.rs            Inbound adapter: REST, WebSocket, /pair, /panel/
    console.rs        Inbound adapter: QR code and commands in the terminal
    app.rs            Composition root: picks the adapters and wires everything
  tests/              Tests of each module, in the same folders as src/. The modules include them, so they also reach what is private
```

Architecture: hexagonal (ports and adapters), an in-process event bus and lightweight DDD. The Tauri window is another inbound adapter around `core`, in the same process. It uses no network, so a phone can never change what the buttons open.

## Run

```bash
# Build the panel and the editor first: pnpm install && pnpm build in panel/ and then in agent/editor/
cd desktop   # or core, to run without a window
cargo run -- --lan --panel-dir ../../panel/dist
cargo test   # in core
```

After changing the editor, build it again and then `desktop`, which carries its files inside.

Options: `--port` (default 8765), `--lan` (listen on the local network), `--no-usb` (leave the USB cable alone), `--config <file>`, `--panel-dir <dir>`.

## Windows installer

```bash
cd desktop
npx @tauri-apps/cli@2 build   # target/release/bundle/nsis/
```

It installs for the current user, without administrator rights, and carries the panel inside. The installed program has no terminal: opened without options, it listens on the local network as with `--lan`, and an error that stops it comes in a message. It is not signed, so Windows may warn about an unknown publisher.

## USB

The agent follows the phones that `adb` sees and runs `adb reverse tcp:8765 tcp:<port>` on each one, so `127.0.0.1:8765` on the phone leads to the agent. It does this for every phone with USB debugging accepted, and starts the `adb` server if it isn't running. The cable gives no access by itself: the phone still has to be paired.

## Paired devices

**Phones**, in the window, pairs and removes devices. The terminal does it too:

| Command | What it does |
| --- | --- |
| Enter | Shows a new QR code. It works once, for 5 minutes. |
| `devices` | Lists the paired devices. |
| `forget 1` | Removes the first one and cuts its connection. |

They are kept in `devices.json` next to the configuration file, with only a hash of each device's key.

## Theme

`theme` lists the panel's themes and `theme modern` changes it on every open panel. The choice is saved in the configuration file, keeping any edit made to it since the agent started. A new theme also needs its id in `THEMES`, in `domain/config.rs`.

## Certificate

The agent only speaks HTTPS. On first start it signs its own certificate and keeps it, with the private key, in `identity.pem` next to the configuration file. Keep that file private. Deleting it creates a new certificate, and every phone will have to be paired again.
