import "../../../panel/src/styles";
import type { AgentApi } from "../../../panel/src/core/api";
import type { Connection } from "../../../panel/src/core/connection";
import { renderPages } from "../../../panel/src/core/pages";
import { applyTheme } from "../../../panel/src/core/theme";
import type { PublicAction, StreamEvent } from "../../../panel/src/core/types";
import { registerBuiltInWidgets } from "../../../panel/src/widgets";
import type { Grid, Page, Pomodoro, Wellness } from "./config";

export interface PreviewRequest {
  theme: string;
  grid: Grid;
  page: Page;
  actions: PublicAction[];
  pomodoro: Pomodoro;
  wellness: Wellness;
}

registerBuiltInWidgets();

const app = document.getElementById("app")!;
let clear = () => {};

window.addEventListener("message", (message: MessageEvent<PreviewRequest>) => {
  if (message.origin !== window.location.origin) return;
  const { theme, grid, page, actions, pomodoro, wellness } = message.data;
  applyTheme(theme);
  clear();
  const byId = new Map(actions.map((action) => [action.id, action]));
  clear = renderPages(app, { grid, pages: [page] }, (options) => ({
    options,
    actions: byId,
    api: {} as AgentApi, // buttons can't be pressed here: the editor covers the frame
    connection: sampleConnection(pomodoro, wellness),
    toast: () => {},
  }));
  const gap = getComputedStyle(document.documentElement).getPropertyValue("--gap");
  window.parent.postMessage({ gap: Number.parseFloat(gap) }, window.location.origin);
});

/** Made-up readings, so a chart looks like a chart. */
const sampleConnection = (pomodoro: Pomodoro, wellness: Wellness) => ({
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
    if (topic !== "stats.cpu") return () => {};
    let tick = 0;
    const next = () => {
      tick += 1;
      const usage = 38 + 18 * Math.sin(tick / 6) + 9 * Math.sin(tick / 2.3);
      handler({ type: "stats.cpu", name: "Sample data", usage, cores: Array<number>(8).fill(usage) });
    };
    for (let i = 0; i < 90; i++) next();
    const timer = setInterval(next, 1000);
    return () => clearInterval(timer);
  },
}) as unknown as Connection;

window.parent.postMessage({ ready: true }, window.location.origin);
