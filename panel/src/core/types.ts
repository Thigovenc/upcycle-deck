// Shapes shared with the agent (see protocol/README.md).

export interface Grid {
  columns: number;
  rows: number;
}

export interface WidgetPlacement {
  widget: string;
  x: number;
  y: number;
  w: number;
  h: number;
  options?: Record<string, unknown>;
}

export interface Page {
  name: string;
  widgets: WidgetPlacement[];
}

export interface Layout {
  grid: Grid;
  pages: Page[];
}

export interface PublicAction {
  id: string;
  label: string;
  icon?: string;
  kind: "app" | "url";
}

export interface PanelConfig {
  theme: string;
  layout: Layout;
  actions: PublicAction[];
  /** Changes whenever the pages have to be drawn again. */
  revision: string;
}

export interface CpuStats {
  type: "stats.cpu";
  name: string;
  usage: number;
  cores: number[];
}

/** Sent on subscribing and whenever the theme changes on the PC. */
export interface ThemeChange {
  type: "theme";
  id: string;
}

/** Sent on subscribing and whenever the pages or the buttons change on the PC. */
export interface LayoutChange {
  type: "layout";
  revision: string;
}

/** Sent on subscribing and whenever the timer starts, stops or changes phase. It counts down here in between. */
export interface PomodoroState {
  type: "pomodoro";
  phase: "focus" | "short_break" | "long_break";
  running: boolean;
  left_ms: number;
  total_ms: number;
  /** Focus sessions finished since the last long break, out of `sessions`. */
  done: number;
  sessions: number;
  /** The time of the previous phase has just run out. */
  finished: boolean;
}

/** Every message the agent can push over the stream. */
export type StreamEvent = CpuStats | ThemeChange | LayoutChange | PomodoroState;
