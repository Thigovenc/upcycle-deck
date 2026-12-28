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
}

export interface CpuStats {
  type: "stats.cpu";
  name: string;
  usage: number;
  cores: number[];
}

/** Every message the agent can push over the stream. */
export type StreamEvent = CpuStats;
