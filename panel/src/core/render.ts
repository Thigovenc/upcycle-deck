import { getWidget, type WidgetContext, type WidgetInstance } from "./registry";
import type { Page, Grid } from "./types";

/** The card frame every widget lives in. The theme decides how it looks. */
function card(title: string | undefined, label: string, accent: string): { root: HTMLElement; body: HTMLElement } {
  const root = document.createElement("section");
  root.className = "card";
  root.dataset.accent = accent;
  if (title) {
    const bar = document.createElement("header");
    bar.className = "card__bar";
    const name = document.createElement("span");
    name.className = "card__title";
    name.textContent = title;
    // Themes without a title bar show the plain name instead of the window title.
    const plain = document.createElement("span");
    plain.className = "card__label";
    plain.textContent = label;
    const controls = document.createElement("span");
    controls.className = "card__controls";
    controls.setAttribute("aria-hidden", "true");
    controls.innerHTML = "<i>–</i><i>□</i><i>×</i>";
    bar.append(name, plain, controls);
    root.append(bar);
  } else {
    root.classList.add("card--frameless");
  }
  const body = document.createElement("div");
  body.className = "card__body";
  root.append(body);
  return { root, body };
}

/** Draws one page on the landscape grid. In portrait, CSS stacks the widgets in reading order. */
export function renderPage(
  container: HTMLElement,
  page: Page,
  grid: Grid,
  ctxFor: (options: Record<string, unknown>) => WidgetContext,
): WidgetInstance[] {
  container.replaceChildren();
  container.className = "page";
  container.style.setProperty("--grid-columns", String(grid.columns));
  container.style.setProperty("--grid-rows", String(grid.rows));

  const ordered = [...page.widgets].sort((a, b) => a.y - b.y || a.x - b.x);
  const instances: WidgetInstance[] = [];
  for (const placed of ordered) {
    const def = getWidget(placed.widget);
    const options = placed.options ?? {};
    const { root, body } = card(def?.title?.(options), def?.name ?? "", placed.widget);
    root.style.gridColumn = `${placed.x + 1} / span ${placed.w}`;
    root.style.gridRow = `${placed.y + 1} / span ${placed.h}`;
    // Portrait spans: at most two columns; small widgets keep one row.
    root.style.setProperty("--pw", String(Math.min(placed.w, 2)));
    root.style.setProperty("--ph", String(placed.w >= 2 ? placed.h : 1));
    container.append(root);
    if (!def) {
      body.textContent = `Unknown widget "${placed.widget}"`;
      continue;
    }
    instances.push(def.create(body, ctxFor(options)));
  }
  return instances;
}
