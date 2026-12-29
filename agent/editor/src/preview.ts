import "../../../panel/src/styles";
import type { AgentApi } from "../../../panel/src/core/api";
import type { Connection } from "../../../panel/src/core/connection";
import { renderPages } from "../../../panel/src/core/pages";
import { applyTheme } from "../../../panel/src/core/theme";
import type { PublicAction, StreamEvent } from "../../../panel/src/core/types";
import { registerBuiltInWidgets } from "../../../panel/src/widgets";
import { dayKey } from "../../../panel/src/widgets/calendar/events";
import type { Grid, Page, Pomodoro, Processes, Wellness } from "./config";

export interface PreviewRequest {
  theme: string;
  grid: Grid;
  page: Page;
  actions: PublicAction[];
  pomodoro: Pomodoro;
  wellness: Wellness;
  processes: Processes;
}

registerBuiltInWidgets();

const app = document.getElementById("app")!;
let clear = () => {};

window.addEventListener("message", (message: MessageEvent<PreviewRequest>) => {
  if (message.origin !== window.location.origin) return;
  const { theme, grid, page, actions, pomodoro, wellness, processes } = message.data;
  applyTheme(theme);
  clear();
  const byId = new Map(actions.map((action) => [action.id, action]));
  clear = renderPages(app, { grid, pages: [page] }, (options) => ({
    options,
    actions: byId,
    api: {} as AgentApi, // buttons can't be pressed here: the editor covers the frame
    connection: sampleConnection(pomodoro, wellness, processes),
    toast: () => {},
  }));
  const gap = getComputedStyle(document.documentElement).getPropertyValue("--gap");
  window.parent.postMessage({ gap: Number.parseFloat(gap) }, window.location.origin);
});

const GB = 1024 ** 3;

/** Made-up readings, so a chart looks like a chart. */
const sampleConnection = (pomodoro: Pomodoro, wellness: Wellness, { can_end }: Processes) => ({
  on(topic: string, handler: (event: StreamEvent) => void): () => void {
    if (topic === "pomodoro") {
      const total_ms = pomodoro.focus * 60_000;
      handler({ type: topic, phase: "focus", running: false, left_ms: total_ms, total_ms, done: 1, sessions: 4, finished: false });
    }
    if (topic === "water") handler({ type: topic, goal_ml: wellness.water_ml, taken: ["morning"] });
    if (topic === "breaks") {
      const total_ms = wellness.break_minutes * 60_000;
      handler({ type: topic, left_ms: total_ms * 0.6, total_ms, finished: false });
    }
    if (topic === "media") {
      const track = { title: "Song title", artist: "Artist", playing: true, can_next: true, can_previous: true, cover: null };
      handler({ type: topic, track, volume: { level: 60, muted: false } });
    }
    if (topic === "tasks") {
      const texts = ["Buy coffee", "Call the bank", "Study for an hour", "Water the plants"];
      handler({ type: topic, tasks: texts.map((text, i) => ({ id: i, text, done: i === 3 })) });
    }
    if (topic === "ai.sessions") {
      const sessions = [
        { name: "Fix the login", state: "waiting" as const, seconds: 130 },
        { name: "Write the tests", state: "busy" as const, seconds: 20 },
        { name: "Update the docs", state: "idle" as const, seconds: 5000 },
      ];
      handler({ type: topic, sessions });
    }
    if (topic === "calendar") {
      const on = (days: number, time: string | null, title: string) => {
        const date = new Date();
        date.setDate(date.getDate() + days);
        return { day: dayKey(date), time, title };
      };
      handler({ type: topic, events: [on(1, "14:30", "Dentist"), on(3, null, "Holiday"), on(6, "09:00", "Class")] });
    }
    if (topic === "stats.disks") {
      const disk = (name: string, used: number, total: number) => ({ name, used: used * GB, total: total * GB });
      handler({ type: topic, disks: [disk("C:", 310, 476), disk("D:", 870, 931)] });
    }
    if (topic === "stats.processes") {
      const program = (name: string, usage: number, gb: number, can = can_end) => ({ name, usage, memory: gb * GB, can_end: can });
      const programs = [program("game", 34, 4.2), program("browser", 6.1, 2.7), program("music", 1.2, 0.6)];
      handler({ type: topic, programs: [...programs, program("system", 0.8, 0.5, false), program("chat", 0.4, 0.4)] });
    }
    if (!["stats.cpu", "stats.gpu", "stats.memory", "stats.network", "stats.ping"].includes(topic)) return () => {};
    let tick = 0;
    const next = () => {
      tick += 1;
      const usage = 38 + 18 * Math.sin(tick / 6) + 9 * Math.sin(tick / 2.3);
      if (topic === "stats.cpu") handler({ type: topic, name: "Sample data", usage, cores: Array<number>(8).fill(usage) });
      if (topic === "stats.gpu") {
        const memory = { memory_used: 3.2 * GB, memory_total: 8 * GB };
        handler({ type: topic, gpu: { name: "Sample data", usage, ...memory, temperature: 48 + usage / 8 } });
      }
      if (topic === "stats.ping") handler({ type: topic, server: "1.1.1.1", ms: Math.round(12 + usage / 8) });
      if (topic === "stats.memory") handler({ type: topic, used: (12 + usage / 20) * GB, total: 32 * GB });
      if (topic === "stats.network") handler({ type: topic, down: usage * 0.0002 * GB, up: usage * 0.00001 * GB });
    };
    for (let i = 0; i < 90; i++) next();
    const timer = setInterval(next, 1000);
    return () => clearInterval(timer);
  },
}) as unknown as Connection;

window.parent.postMessage({ ready: true }, window.location.origin);
