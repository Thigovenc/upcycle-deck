// Runs inside the pages before their own code: stands in for the agent, with made-up data.
(() => {
  const GB = 1024 ** 3;
  const place = (widget, x, y, w, h, options = {}) => ({ widget, x, y, w, h, options });
  const actions = [
    { id: "files", label: "Files", icon: "folder", type: "app", command: "explorer.exe" },
    { id: "music", label: "Music", icon: "play", type: "app", command: "spotify.exe" },
    { id: "calculator", label: "Calculator", icon: "calculator", type: "app", command: "calc.exe" },
    { id: "mute", label: "Mute", icon: "mic", type: "keys", keys: "Ctrl+Shift+M" },
  ];
  const config = {
    theme: new URLSearchParams(location.search).get("theme") ?? "retro",
    layout: {
      grid: { columns: 4, rows: 2 },
      pages: [
        { name: "Main", widgets: [place("cpu", 0, 0, 2, 2), ...actions.map((a, i) => place("button", 2 + (i % 2), i >> 1, 1, 1, { action: a.id }))] },
        { name: "System", widgets: [place("cpu", 0, 0, 2, 1), place("gpu", 2, 0, 2, 1), place("memory", 0, 1, 1, 1), place("disks", 1, 1, 1, 1), place("network", 2, 1, 1, 1), place("ping", 3, 1, 1, 1)] },
        { name: "Media", widgets: [place("media", 0, 0, 4, 2)] },
        { name: "Today", widgets: [place("tasks", 0, 0, 2, 2), place("calendar", 2, 0, 2, 2)] },
        { name: "Focus", widgets: [place("pomodoro", 0, 0, 4, 2)] },
        { name: "Wellness", widgets: [place("water", 0, 0, 2, 2), place("breaks", 2, 0, 2, 2)] },
      ],
    },
    actions,
    pomodoro: { focus: 25, short_break: 5, long_break: 15 },
    wellness: { water_ml: 2000, break_minutes: 60 },
    processes: { can_end: false },
  };

  // The editor asks its window (Tauri).
  const answers = {
    load_config: () => config,
    themes: () => ["retro", "modern", "terminal", "minimal", "eink"],
    devices: () => [{ id: "1", name: "Old phone" }],
    tasks: () => [],
    calendar_status: () => ({ connected: false }),
  };
  window.__TAURI_INTERNALS__ = { invoke: async (command) => answers[command]?.() ?? null, transformCallback: () => 0 };
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
  if (!location.pathname.startsWith("/panel")) return;

  // The panel asks the agent (HTTP and WebSocket).
  const day = (days) => {
    const d = new Date();
    d.setDate(d.getDate() + days);
    return [d.getFullYear(), d.getMonth() + 1, d.getDate()].map((n) => String(n).padStart(2, "0")).join("-");
  };
  const state = {
    media: { type: "media", track: { title: "Late Night Drive", artist: "Sample Band", playing: true, can_next: true, can_previous: true, cover: null }, volume: { level: 60, muted: false } },
    tasks: { type: "tasks", tasks: ["Buy coffee", "Call the bank", "Study for an hour", "Water the plants"].map((text, id) => ({ id, text, done: id === 3 })) },
    calendar: { type: "calendar", events: [{ day: day(1), time: "14:30", title: "Dentist" }, { day: day(3), time: null, title: "Day off" }] },
    pomodoro: { type: "pomodoro", phase: "focus", running: false, left_ms: 1_500_000, total_ms: 1_500_000, done: 1, sessions: 4, finished: false },
    water: { type: "water", goal_ml: 2000, taken: ["morning"] },
    breaks: { type: "breaks", left_ms: 2_100_000, total_ms: 3_600_000, finished: false },
    disks: { type: "stats.disks", disks: [{ name: "C:", used: 310 * GB, total: 476 * GB }, { name: "D:", used: 870 * GB, total: 931 * GB }] },
  };
  let tick = 0;
  const readings = () => {
    tick += 1;
    const usage = 38 + 18 * Math.sin(tick / 6) + 9 * Math.sin(tick / 2.3);
    return [
      { type: "stats.cpu", name: "Sample data", usage, cores: Array.from({ length: 8 }, (_, i) => Math.max(4, usage + 14 * Math.sin(tick / 3 + i))) },
      { type: "stats.gpu", gpu: { name: "Sample data", usage: 90 - usage, memory_used: 3.2 * GB, memory_total: 8 * GB, temperature: 48 + usage / 8 } },
      { type: "stats.memory", used: (12 + usage / 20) * GB, total: 32 * GB },
      { type: "stats.network", down: usage * 0.0002 * GB, up: usage * 0.00001 * GB },
      { type: "stats.ping", server: "1.1.1.1", ms: Math.round(12 + usage / 8) },
    ];
  };
  let socket;
  const push = (event) => socket?.onmessage?.({ data: JSON.stringify(event) });
  window.WebSocket = class {
    readyState = 1;
    constructor() {
      socket = this;
      setTimeout(() => this.onopen?.({}));
    }
    send() {
      if (this.told) return;
      this.told = true;
      setTimeout(() => {
        for (let i = 0; i < 90; i++) readings().forEach(push);
        Object.values(state).forEach(push);
        setInterval(() => readings().forEach(push), 1000);
      });
    }
    close() {}
  };
  window.fetch = async (url, { method = "GET" } = {}) => {
    const path = String(url).replace(/^.*\/api\//, "");
    const [topic, id] = path.split("/");
    if (path === "config") {
      const seen = config.actions.map(({ id, label, icon, type }) => ({ id, label, icon, kind: type }));
      return Response.json({ theme: config.theme, layout: config.layout, actions: seen, revision: "1" });
    }
    if (topic === "tasks") state.tasks.tasks[Number(id)].done = method === "PUT";
    if (topic === "media") state.media.track.playing = !state.media.track.playing;
    if (topic === "pomodoro") state.pomodoro.running = !state.pomodoro.running;
    if (topic === "water") state.water.taken = [...state.water.taken, id];
    if (state[topic]) setTimeout(() => push(state[topic]));
    return Response.json({});
  };
})();
