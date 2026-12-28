import type { WidgetContext } from "./registry";
import { renderPage } from "./render";
import type { Layout } from "./types";

const STORAGE_KEY = "upcycle.page";

/**
 * Draws every page side by side. Swiping is the browser's own scrolling, which stays smooth on old phones.
 * All pages stay alive, so charts keep their history while another page is showing.
 */
export function renderPages(
  app: HTMLElement,
  layout: Layout,
  ctxFor: (options: Record<string, unknown>) => WidgetContext,
): void {
  const track = document.createElement("div");
  track.className = "pages";
  for (const page of layout.pages) {
    const el = document.createElement("section");
    renderPage(el, page, layout.grid, ctxFor);
    el.setAttribute("aria-label", page.name);
    track.append(el);
  }
  app.replaceChildren(track);
  if (layout.pages.length < 2) return;

  const nav = document.createElement("nav");
  nav.className = "dots";
  nav.setAttribute("aria-label", "Pages");
  const dots = layout.pages.map((page, i) => {
    const dot = document.createElement("button");
    dot.type = "button";
    dot.className = "dots__dot";
    dot.setAttribute("aria-label", page.name);
    dot.addEventListener("click", () => show(i, true));
    return dot;
  });
  nav.append(...dots);
  app.append(nav);

  let current = -1;
  const mark = (index: number) => {
    if (index === current) return;
    current = index;
    dots.forEach((dot, i) => {
      if (i === index) dot.setAttribute("aria-current", "page");
      else dot.removeAttribute("aria-current");
    });
    remember(index);
  };
  const show = (index: number, animate: boolean) => {
    const smooth = animate && document.documentElement.dataset.motion === "full";
    track.scrollTo({ left: index * track.clientWidth, behavior: smooth ? "smooth" : "auto" });
  };

  // Rotating the phone changes the width, and the scroll event that follows is not a swipe.
  let width = track.clientWidth;
  track.addEventListener("scroll", () => {
    if (track.clientWidth === width && width > 0) mark(Math.round(track.scrollLeft / width));
  });
  new ResizeObserver(() => {
    width = track.clientWidth;
    show(current, false);
  }).observe(track);

  // The app loads the panel again whenever the PC comes back: return to the same page.
  mark(Math.min(lastPage(), layout.pages.length - 1));
  show(current, false);
}

function lastPage(): number {
  try {
    const saved = Number(localStorage.getItem(STORAGE_KEY));
    return Number.isInteger(saved) && saved > 0 ? saved : 0;
  } catch {
    return 0; // storage can be turned off
  }
}

function remember(index: number): void {
  try {
    localStorage.setItem(STORAGE_KEY, String(index));
  } catch {
    // The panel just starts on the first page next time.
  }
}
