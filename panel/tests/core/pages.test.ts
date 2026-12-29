import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { renderPages } from "../../src/core/pages";
import { registerWidget, type WidgetContext } from "../../src/core/registry";
import type { Layout } from "../../src/core/types";

const WIDTH = 400;

function layout(...names: string[]): Layout {
  return { grid: { columns: 4, rows: 2 }, pages: names.map((name) => ({ name, widgets: [] })) };
}

describe("renderPages", () => {
  let app: HTMLElement;
  let resized: () => void;
  const ctx = () => ({}) as WidgetContext;
  const current = () => app.querySelector("[aria-current]")?.getAttribute("aria-label");
  const track = () => app.querySelector<HTMLElement>(".pages")!;

  function swipeTo(index: number): void {
    track().scrollLeft = index * WIDTH;
    track().dispatchEvent(new Event("scroll"));
  }

  beforeEach(() => {
    localStorage.clear();
    app = document.createElement("main");
    vi.stubGlobal("ResizeObserver", class {
      constructor(callback: () => void) {
        resized = callback;
      }
      observe() {}
      disconnect() {}
    });
    vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(WIDTH);
    HTMLElement.prototype.scrollTo = function (this: HTMLElement, options?: ScrollToOptions | number) {
      this.scrollLeft = (options as ScrollToOptions).left!;
    } as typeof HTMLElement.prototype.scrollTo;
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  it("lets go of its widgets when asked", () => {
    const destroy = vi.fn();
    registerWidget({ id: "probe", name: "Probe", needs: [], defaultSize: { w: 1, h: 1 }, minSize: { w: 1, h: 1 }, create: () => ({ destroy }) });
    const pages = layout("Main", "Media");
    for (const page of pages.pages) page.widgets.push({ widget: "probe", x: 0, y: 0, w: 1, h: 1 });
    renderPages(app, pages, ctx)();
    expect(destroy).toHaveBeenCalledTimes(2);
  });

  it("shows no dots when there is a single page", () => {
    renderPages(app, layout("Main"), ctx);
    expect(app.querySelectorAll(".page")).toHaveLength(1);
    expect(app.querySelector(".dots")).toBeNull();
  });

  it("marks the page that was swiped to and returns to it next time", () => {
    renderPages(app, layout("Main", "Media", "Deck"), ctx);
    expect(current()).toBe("Main");
    swipeTo(2);
    expect(current()).toBe("Deck");
    renderPages(app, layout("Main", "Media", "Deck"), ctx);
    expect(current()).toBe("Deck");
    expect(track().scrollLeft).toBe(2 * WIDTH);
  });

  it("goes to a page when its dot is pressed", () => {
    renderPages(app, layout("Main", "Media"), ctx);
    app.querySelector<HTMLElement>('.dots [aria-label="Media"]')!.click();
    expect(track().scrollLeft).toBe(WIDTH);
  });

  it("opens the last page when the saved one no longer exists", () => {
    localStorage.setItem("upcycle.page", "7");
    renderPages(app, layout("Main", "Media"), ctx);
    expect(current()).toBe("Media");
  });

  it("stays on the same page when the phone rotates", () => {
    renderPages(app, layout("Main", "Media", "Deck"), ctx);
    swipeTo(1);
    vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(800);
    track().dispatchEvent(new Event("scroll"));
    resized();
    expect(current()).toBe("Media");
    expect(track().scrollLeft).toBe(800);
  });
});
