import type { Grid, Layout, Page, PublicAction, WidgetPlacement } from "../../../panel/src/core/types";

export type { Grid, Page, WidgetPlacement };

/** Mirrors `Action` in the agent's `domain/action.rs`. */
export type Action = { id: string; label: string; icon?: string } & (
  | { type: "app"; command: string; args?: string[] }
  | { type: "url"; url: string }
  | { type: "keys"; keys: string }
);

export const HELD_KEYS = ["Ctrl", "Alt", "Shift", "Win"];

/** The keys a shortcut can end with. Mirrors the agent's `domain/keys.rs`. */
export const KEYS = [
  ..."ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
  ...Array.from({ length: 24 }, (_, i) => `F${i + 1}`),
  ..."Enter Escape Tab Space Backspace Delete Insert Home End PageUp PageDown Up Down Left Right PrintScreen".split(" "),
];

/** Splits `Ctrl+Shift+M`. The key is empty until one is chosen. */
export function readKeys(text: string): { held: string[]; key: string } {
  const parts = text.split("+").map((part) => part.trim().toLowerCase());
  return {
    held: HELD_KEYS.filter((name) => parts.slice(0, -1).includes(name.toLowerCase())),
    key: KEYS.find((name) => name.toLowerCase() === parts.at(-1)) ?? "",
  };
}

export function writeKeys(held: string[], key: string): string {
  return [...HELD_KEYS.filter((name) => held.includes(name)), key].join("+");
}

/** Minutes. Mirrors `PomodoroSettings` in the agent's `domain/pomodoro.rs`. */
export interface Pomodoro {
  focus: number;
  short_break: number;
  long_break: number;
}

/** Mirrors `WellnessSettings` in the agent's `domain/wellness.rs`. */
export interface Wellness {
  water_ml: number;
  break_minutes: number;
}

/** Mirrors `ProcessSettings` in the agent's `domain/processes.rs`. */
export interface Processes {
  can_end: boolean;
}

/** Mirrors `AgentConfig` in the agent's `domain/config.rs`. */
export interface Config {
  theme: string;
  layout: Layout;
  actions: Action[];
  pomodoro: Pomodoro;
  wellness: Wellness;
  processes: Processes;
}

export interface Size {
  w: number;
  h: number;
}

export interface Rect extends Size {
  x: number;
  y: number;
}

/** Inside the grid and not on top of another widget. `self` is the index of the widget being moved. */
export function fits(page: Page, grid: Grid, rect: Rect, self = -1): boolean {
  const inside =
    rect.x >= 0 && rect.y >= 0 && rect.w > 0 && rect.h > 0 && rect.x + rect.w <= grid.columns && rect.y + rect.h <= grid.rows;
  return (
    inside &&
    page.widgets.every(
      (w, i) => i === self || rect.x >= w.x + w.w || w.x >= rect.x + rect.w || rect.y >= w.y + w.h || w.y >= rect.y + rect.h,
    )
  );
}

/** The first place for a new widget: at its usual size, or at its smallest if the page is crowded. */
export function freeSpot(page: Page, grid: Grid, usual: Size, smallest: Size): Rect | null {
  for (const size of [usual, smallest]) {
    for (let y = 0; y < grid.rows; y++) {
      for (let x = 0; x < grid.columns; x++) {
        const rect = { x, y, ...size };
        if (fits(page, grid, rect)) return rect;
      }
    }
  }
  return null;
}

/** A readable id that no other action uses, e.g. `vs-code-2`. */
export function newActionId(label: string, actions: Action[]): string {
  const base =
    label
      .normalize("NFD")
      .toLowerCase()
      .replace(/[\u0300-\u036f]/g, "")
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-|-$/g, "") || "shortcut";
  const used = new Set(actions.map((a) => a.id));
  let id = base;
  for (let n = 2; used.has(id); n++) id = `${base}-${n}`;
  return id;
}

/** Removes an action and leaves the buttons that used it empty. */
export function withoutAction(config: Config, id: string): Config {
  const free = (w: WidgetPlacement): WidgetPlacement => (w.options?.action === id ? { ...w, options: {} } : w);
  return {
    ...config,
    actions: config.actions.filter((a) => a.id !== id),
    layout: { ...config.layout, pages: config.layout.pages.map((p) => ({ ...p, widgets: p.widgets.map(free) })) },
  };
}

export function publicView(action: Action): PublicAction {
  return { id: action.id, label: action.label, icon: action.icon, kind: action.type };
}

/** What stops this configuration from being saved, in words. The agent checks everything again. */
export function problem(config: Config): string | null {
  for (const action of config.actions) {
    const name = action.label.trim() || "with no name";
    if (action.type === "app" && action.command.trim() === "") return `The shortcut "${name}" needs a program to open.`;
    if (action.type === "url" && !/^https?:\/\/./i.test(action.url)) return `The shortcut "${name}" needs a web address.`;
    if (action.type === "keys" && !readKeys(action.keys).key) return `The shortcut "${name}" needs a key to press.`;
  }
  const outside = (value: number, min: number, max: number) => !Number.isInteger(value) || value < min || value > max;
  if (Object.values(config.pomodoro).some((minutes) => outside(minutes, 1, 180))) {
    return "Each part of the Pomodoro takes from 1 to 180 minutes.";
  }
  if (outside(config.wellness.water_ml, 250, 10_000)) return "The water for a day goes from 250 to 10000 ml.";
  if (outside(config.wellness.break_minutes, 1, 240)) return "The reminder to get up comes every 1 to 240 minutes.";
  return null;
}

/** People type `twitch.tv`; the agent wants a full address. */
export function fullUrl(text: string): string {
  const url = text.trim();
  return url === "" || /^[a-z][a-z0-9+.-]*:/i.test(url) ? url : `https://${url}`;
}
