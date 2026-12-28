import type { AgentApi } from "./api";
import type { Connection } from "./connection";
import type { PublicAction } from "./types";

export interface WidgetContext {
  options: Record<string, unknown>;
  actions: Map<string, PublicAction>;
  api: AgentApi;
  connection: Connection;
  toast: (message: string, kind?: "info" | "error") => void;
}

export interface WidgetInstance {
  destroy?(): void;
}

/**
 * Contract every widget follows. Widgets only use theme tokens (CSS variables) for
 * colors, fonts and borders, so any theme works with any widget.
 */
export interface WidgetDefinition {
  id: string;
  name: string;
  /** Title shown in the card frame (a title bar in Retro). Omit for frameless widgets such as buttons. */
  title?: (options: Record<string, unknown>) => string;
  /** Stream topics this widget listens to, e.g. "stats.cpu". */
  needs: string[];
  defaultSize: { w: number; h: number };
  minSize: { w: number; h: number };
  create(body: HTMLElement, ctx: WidgetContext): WidgetInstance;
}

const widgets = new Map<string, WidgetDefinition>();

export function registerWidget(def: WidgetDefinition): void {
  if (widgets.has(def.id)) throw new Error(`Widget "${def.id}" is registered twice`);
  widgets.set(def.id, def);
}

export function getWidget(id: string): WidgetDefinition | undefined {
  return widgets.get(id);
}

export function listWidgets(): WidgetDefinition[] {
  return [...widgets.values()];
}

/** Test helper. */
export function clearWidgets(): void {
  widgets.clear();
}
