# protocol

Messages exchanged between the PC agent and the phone.

Everything goes over TLS on one port; plain HTTP is not answered. The agent signs its own certificate, and the phone accepts only the one whose SHA-256 fingerprint the person confirmed.

## REST (HTTPS)

| Method and path | What it does |
| --- | --- |
| `GET /api/config` | Theme, layout and the public view of each action (`id`, `label`, `icon`, `kind`). Commands never leave the PC. |
| `POST /api/actions/{id}/run` | Runs an action. `204` on success, `404` for an unknown id, `500` with `{ "error": "…" }` if it could not start. |
| `GET /panel/*` | The panel's files. |

## WebSocket `GET /api/stream` (WSS)

The phone says which topics it wants; the agent then sends only those.

```json
// phone → agent
{ "type": "subscribe", "topics": ["stats.cpu"] }

// agent → phone, once per second while someone listens
{ "type": "stats.cpu", "name": "AMD Ryzen 9 7950X 16-Core Processor", "usage": 41.3, "cores": [38.0, 45.1] }
```

Values are percentages from 0 to 100 with one decimal. Future topics: `stats.gpu`, `stats.memory`, `stats.network`, `media`, `ai.usage`, `calendar`, `tasks`, `pomodoro`, `config.changed`.

TypeScript types will be generated from the Rust structs with `ts-rs`; today they live in `panel/src/core/types.ts`.
