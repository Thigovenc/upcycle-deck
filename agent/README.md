# agent

The agent that runs on the PC (Windows and Linux), built in Rust with Tauri 2.

- Collects system data (CPU, GPU, memory, network, media, AI, calendar).
- Runs the actions behind the deck buttons.
- Stores the configuration and serves the panel and the API (REST + WebSocket) to the phone.
- Ships the visual editor (`editor/`, in React) in its own window.

Architecture: hexagonal (ports and adapters), an in-process event bus and lightweight DDD.

```
src-tauri/src/
  domain/        Layout, Page, Widget, Action, Device, Task, Pomodoro
  application/   Use cases
  ports/         Traits the domain depends on
  adapters/      windows/ · linux/ · common/ · storage/
  bus/           Event topics
  api/           REST, WebSocket, /panel/
  tauri/         Commands called by the editor
editor/          Visual editor (React + TypeScript)
```

🚧 No code yet: work starts in Phase 1.
