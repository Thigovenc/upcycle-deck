# protocol

Messages exchanged between the PC agent and the phone.

Everything goes over TLS on one port; plain HTTP is not answered. The agent signs its own certificate, and the phone accepts only the one whose SHA-256 fingerprint came in the QR code or was confirmed by the person.

## Pairing

The agent shows a QR code with everything the phone needs:

```
upcycledeck://pair?address=192.168.0.10:8765&code=ABCD2345&cert=<SHA-256 of the certificate, 64 hex digits>
```

1. The phone opens `GET /pair`, which holds no secret, and checks the certificate it came with.
2. It opens `GET /pair?code=…&name=…`. The code works once, for 5 minutes, and is dropped after 5 wrong attempts.
3. The agent answers with the device's own key in the cookie `upcycle_key` (`Secure`, `HttpOnly`, `SameSite=Strict`) and redirects to the panel. The PC stores only the key's SHA-256.

Everything under `/api/` needs that cookie. Without a valid one the answer is `401`; a request coming from another site gets `403`. When a device is removed, its open WebSocket is closed too.

## Discovery

With `--lan` the agent announces itself on the local network over mDNS, as the service `_upcycledeck._tcp` with the name `Upcycle Deck XXXXXXXX`: the first 8 hex digits of its certificate's fingerprint. A paired phone that can't reach the PC looks for that name.

The name proves nothing, since anyone can announce it. The phone first makes a TLS handshake and only uses an address whose certificate is the paired one.

Over a USB cable the agent is always at `127.0.0.1:8765` on the phone, whatever port it uses on the PC. The phone tries that address first, with the same certificate check.

## REST (HTTPS)

| Method and path | What it does |
| --- | --- |
| `GET /pair` | A form for the pairing code. |
| `GET /pair?code=…&name=…` | Pairs the device: `303` to `/panel/` with the key, or `403` if the code is wrong, used or expired. |
| `GET /api/config` | Theme, layout, the public view of each action (`id`, `label`, `icon`, and `kind`: `app`, `url` or `keys`) and the `revision` they add up to. A panel that hears another revision on the stream asks again. Commands and keys never leave the PC. |
| `POST /api/actions/{id}/run` | Runs an action. `204` on success, `404` for an unknown id, `500` with `{ "error": "…" }` if it did not work. |
| `POST /api/pomodoro/{command}` | `start`, `pause`, `skip` or `reset` the timer. `204`, or `400` for anything else. The new state arrives on the stream. |
| `PUT /api/water/{period}` | Marks the water of the `morning`, `afternoon` or `evening` as drunk; `DELETE` takes the mark back. `204`, or `400` for another period. |
| `POST /api/breaks/restart` | The person got up, so the time sitting counts from the beginning. `204`. |
| `POST /api/processes/{name}/end` | Ends every process of a program, then `204`. `403` while the person has not allowed it on the PC, or if the PC needs the program; `404` if it is not running; `500` if the system refused. |
| `POST /api/media/{command}` | `toggle` (play or pause), `next` or `previous`, then `204`; `500` if the player did not do it. |
| `GET /api/media/cover` | The picture of what is playing, or `404`. |
| `PUT /api/volume/{level}` | Sets the volume of the PC, from `0` to `100`. `204`. |
| `PUT /api/volume/mute` | Silences the PC; `DELETE` brings the sound back. `204`. |
| `PUT /api/tasks/{id}/done` | Marks a task as done; `DELETE` takes the mark back. `204`, or `404` if it is not on the list any more. Tasks are written and removed only on the PC. |
| `GET /panel/*` | The panel's files. Public: they hold no data. |

There is no way to change the configuration over the network, on purpose: it says which programs the buttons start. Only the editor and the terminal on the PC can.

## WebSocket `GET /api/stream` (WSS)

The phone says which topics it wants; the agent then sends only those.

```json
// phone → agent
{ "type": "subscribe", "topics": ["stats.cpu", "theme"] }

// agent → phone, once per second while someone listens
{ "type": "stats.cpu", "name": "AMD Ryzen 9 7950X 16-Core Processor", "usage": 41.3, "cores": [38.0, 45.1] }
{ "type": "stats.memory", "used": 13800000000, "total": 16900000000 }
{ "type": "stats.network", "down": 1150000, "up": 17400 }

// agent → phone, every second, only while a page has the widget
{ "type": "stats.gpu", "gpu": { "name": "NVIDIA GeForce RTX 4060", "usage": 21.7, "memory_used": 1740000000, "memory_total": 8340000000, "temperature": 51.6 } }
{ "type": "stats.ping", "server": "1.1.1.1", "ms": 25 }

// agent → phone, every 2 seconds, only while a page has the widget
{ "type": "ai.sessions", "sessions": [{ "name": "Fix the login", "state": "waiting", "seconds": 130 }] }

// agent → phone, every 3 seconds while someone listens
{ "type": "stats.disks", "disks": [{ "name": "C:", "used": 453000000000, "total": 510000000000 }] }

// agent → phone, every 2 seconds while someone listens and a page has the widget: the five heaviest programs
{ "type": "stats.processes", "programs": [{ "name": "firefox", "usage": 6.1, "memory": 2500000000, "can_end": false }] }

// agent → phone, right after subscribing to "theme" and whenever it changes on the PC
{ "type": "theme", "id": "modern" }

// agent → phone, right after subscribing to "layout" and whenever the pages or buttons change
{ "type": "layout", "revision": "5f0c1d9a7be24c38" }

// agent → phone, right after subscribing to "pomodoro" and whenever the timer starts, stops or changes phase
{ "type": "pomodoro", "phase": "focus", "running": true, "left_ms": 1312000, "total_ms": 1500000, "done": 1, "sessions": 4, "finished": false }

// agent → phone, right after subscribing to "water", whenever a mark changes and at midnight, when they are cleared
{ "type": "water", "goal_ml": 2000, "taken": ["morning"] }

// agent → phone, right after subscribing to "breaks", when it is time to get up and when the person did
{ "type": "breaks", "left_ms": 2160000, "total_ms": 3600000, "finished": false }

// agent → phone, right after subscribing to "media" and whenever something in it changes
{ "type": "media", "track": { "title": "Song", "artist": "Band", "playing": true, "can_next": true, "can_previous": false, "cover": "9c1e0b7a52d4f836" }, "volume": { "level": 40, "muted": false } }

// agent → phone, right after subscribing to "tasks" and whenever the list changes
{ "type": "tasks", "tasks": [{ "id": 1, "text": "Buy coffee", "done": false }] }
{ "type": "calendar", "events": [{ "day": "2026-12-31", "time": "14:30", "title": "Dentist" }] }
```

CPU values are percentages from 0 to 100 with one decimal, and come with a `temperature` in °C when the PC knows it. In `stats.gpu`, `gpu` is `null` without a card that can be read, and its `temperature` is `null` when the driver doesn't tell. In `stats.ping`, `ms` is `null` without an answer. In `ai.sessions`, `state` is `waiting` (for the person), `busy` or `idle`, and `seconds` tells for how long. Memory and disks are in bytes, and the network in bytes per second. Each program adds up all its processes, and is ranked by its share of the processor or of the memory, whichever is larger. The agent keeps the Pomodoro and the phone only counts down between messages. `phase` is `focus`, `short_break` or `long_break`; `done` counts the focus sessions since the last long break; `finished` is true only when the previous phase has just run out, so panels call for attention. `breaks` works the same way: `left_ms` stays at 0 until the person gets up. In `media`, `track` is `null` when no player is open and `volume` is `null` when there is nothing to play sound on; `cover` changes with the picture, so panels know when to ask for it again. `tasks` always brings the whole list, in the order it was written. In `calendar`, `events` is `null` when no calendar is connected or it was not read yet; days and times are on the clock of the PC, `time` is `null` when the event takes the whole day, and an event of three days comes three times. Future topics: `ai.usage`.

TypeScript types will be generated from the Rust structs with `ts-rs`; today they live in `panel/src/core/types.ts`.
