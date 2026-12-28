# protocol

Definition of the messages exchanged between the PC agent and the phone.

- **REST (HTTPS):** pairing, layout, icons, actions, tasks and Pomodoro.
- **WebSocket (WSS):** live data by topic (`stats.cpu`, `media`, `ai.usage`, `pomodoro`, `config.changed`…).

TypeScript types will be generated from the Rust structs with `ts-rs`.

🚧 No code yet: work starts in Phase 1.
