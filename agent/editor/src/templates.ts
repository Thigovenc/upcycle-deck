import { getWidget } from "../../../panel/src/core/registry";
import { fits, freeSpot, type Grid, type Page, type Rect } from "./config";

/** A page to start from. Its places are for a grid of 4 columns and 2 rows, the usual one. */
export interface Template {
  name: string;
  about: string;
  widgets: ({ widget: string } & Rect)[];
}

const at = (widget: string, x: number, y: number, w: number, h: number) => ({ widget, x, y, w, h });

export const TEMPLATES: Template[] = [
  { name: "Shortcuts", about: "Eight buttons to set", widgets: Array.from({ length: 8 }, (_, i) => at("button", i % 4, Math.floor(i / 4), 1, 1)) },
  {
    name: "Study",
    about: "Pomodoro and tasks",
    widgets: [at("pomodoro", 0, 0, 2, 2), at("tasks", 2, 0, 2, 2)],
  },
  {
    name: "Work",
    about: "Calendar and buttons",
    widgets: [at("calendar", 0, 0, 2, 2), at("button", 2, 0, 1, 1), at("button", 3, 0, 1, 1), at("button", 2, 1, 1, 1), at("button", 3, 1, 1, 1)],
  },
  {
    name: "Coding",
    about: "Claude Code and Pomodoro",
    widgets: [at("claude", 0, 0, 2, 2), at("pomodoro", 2, 0, 2, 2)],
  },
  {
    name: "Gaming",
    about: "Readings, ping and volume",
    widgets: [at("gpu", 0, 0, 2, 1), at("cpu", 0, 1, 1, 1), at("ping", 1, 1, 1, 1), at("media", 2, 0, 2, 2)],
  },
  {
    name: "System",
    about: "Every reading of the PC",
    widgets: [
      at("cpu", 0, 0, 2, 1),
      at("gpu", 2, 0, 2, 1),
      at("memory", 0, 1, 1, 1),
      at("disks", 1, 1, 1, 1),
      at("network", 2, 1, 1, 1),
      at("ping", 3, 1, 1, 1),
    ],
  },
  {
    name: "Wellness",
    about: "Water and breaks",
    widgets: [at("water", 0, 0, 2, 2), at("breaks", 2, 0, 2, 2)],
  },
];

/** A new page from a template. On a smaller grid, widgets go where they fit and the others are left out. */
export function pageFrom(template: Template, grid: Grid, pages: Page[]): Page {
  const used = new Set(pages.map((page) => page.name));
  let name = template.name;
  for (let n = 2; used.has(name); n++) name = `${template.name} ${n}`;
  const page: Page = { name, widgets: [] };
  for (const { widget, ...rect } of template.widgets) {
    const def = getWidget(widget)!;
    const place = fits(page, grid, rect) ? rect : freeSpot(page, grid, def.defaultSize, def.minSize);
    if (place) page.widgets.push({ widget, ...place, options: {} });
  }
  return page;
}
