# agent

The agent that runs on the PC (Windows and Linux), written in Rust.

- Collects system data and publishes it on an in-process event bus (Phase 1: CPU).
- Runs the actions behind the deck buttons (open a program, open a website).
- Stores the configuration and serves the panel and the API (REST + WebSocket) to the phone.

## Layout

```
core/                 The agent itself (library + `upcycle-agent` binary)
  src/
    domain/           Action, Layout, AgentConfig, CpuSnapshot: rules, no I/O
    ports.rs          Traits the application depends on (CpuSource, ActionRunner, ConfigRepository)
    application/      Use cases: run an action, collect readings
    adapters/         sysinfo CPU, system action runner, JSON config file, TLS certificate
    bus.rs            Event topics (stats.cpu, …)
    api.rs            Inbound adapter: REST, WebSocket, /panel/
    main.rs           Composition root: picks the adapters and wires everything
```

Architecture: hexagonal (ports and adapters), an in-process event bus and lightweight DDD. The Tauri shell (tray icon, editor window, installers) arrives in Phase 3 as another inbound adapter around `core`.

## Run

```bash
cd core
cargo run -- --lan --panel-dir ../../panel/dist   # build the panel first: cd panel && pnpm build
cargo test
```

Options: `--port` (default 8765), `--lan` (listen on the local network), `--config <file>`, `--panel-dir <dir>`.

## Certificate

The agent only speaks HTTPS. On first start it signs its own certificate and keeps it, with the private key, in `identity.pem` next to the configuration file. Keep that file private. Deleting it creates a new certificate, and every phone will ask to confirm the new code.
