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
  kind: "app" | "url" | "keys";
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
  /** In °C. Only sent when the PC knows it, which Windows doesn't. */
  temperature?: number;
}

/** The memory is in bytes. `gpu` is `null` when no graphics card can be read. */
export interface GpuStats {
  type: "stats.gpu";
  gpu: { name: string; usage: number; memory_used: number; memory_total: number; temperature: number | null } | null;
}

/** `ms` is `null` when the server did not answer. */
export interface PingStats {
  type: "stats.ping";
  server: string;
  ms: number | null;
}

/** Bytes. */
export interface MemoryStats {
  type: "stats.memory";
  used: number;
  total: number;
}

/** Bytes. */
export interface DisksStats {
  type: "stats.disks";
  disks: { name: string; used: number; total: number }[];
}

/** Bytes per second. */
export interface NetworkStats {
  type: "stats.network";
  down: number;
  up: number;
}

/** The programs that use the most, the heaviest first. */
export interface ProcessesStats {
  type: "stats.processes";
  /** `usage` is a percentage of the whole processor, `memory` is in bytes. */
  programs: { name: string; usage: number; memory: number; can_end: boolean }[];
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

export type DayPeriod = "morning" | "afternoon" | "evening";

/** Sent on subscribing, whenever a mark changes and at midnight. */
export interface WaterState {
  type: "water";
  goal_ml: number;
  taken: DayPeriod[];
}

/** Sent on subscribing, when it is time to get up and when the person did. It counts down here in between. */
export interface BreaksState {
  type: "breaks";
  /** Zero while it is time to get up. */
  left_ms: number;
  total_ms: number;
  /** It has just become time to get up. */
  finished: boolean;
}

/** Sent on subscribing and whenever something in it changes. */
export interface MediaState {
  type: "media";
  /** `null` when no player is open. `cover` changes with the picture. */
  track: {
    title: string;
    artist: string;
    playing: boolean;
    can_next: boolean;
    can_previous: boolean;
    cover: string | null;
  } | null;
  /** `null` when there is nothing to play sound on. `level` goes from 0 to 100. */
  volume: { level: number; muted: boolean } | null;
}

export interface Task {
  id: number;
  text: string;
  done: boolean;
}

/** Sent on subscribing and whenever the list changes. */
export interface TasksState {
  type: "tasks";
  tasks: Task[];
}

/** On one day; an event of three days comes three times. `time` is `null` when it takes the whole day. */
export interface CalendarEvent {
  /** "2026-12-31" */
  day: string;
  /** "14:30" */
  time: string | null;
  title: string;
}

/** In order. `events` is `null` when no calendar is connected. */
export interface CalendarState {
  type: "calendar";
  events: CalendarEvent[] | null;
}

export interface AiSession {
  name: string;
  state: "waiting" | "busy" | "idle";
  /** For how long it has been like that. */
  seconds: number;
}

/** The open sessions of Claude Code, first the ones that wait for the person. */
export interface AiSessions {
  type: "ai.sessions";
  sessions: AiSession[];
}

/** Every message the agent can push over the stream. */
export type StreamEvent =
  | CpuStats
  | GpuStats
  | PingStats
  | MemoryStats
  | DisksStats
  | NetworkStats
  | ProcessesStats
  | ThemeChange
  | LayoutChange
  | PomodoroState
  | WaterState
  | BreaksState
  | MediaState
  | TasksState
  | AiSessions
  | CalendarState;
