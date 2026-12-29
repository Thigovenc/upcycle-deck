import { afterEach, describe, expect, it, vi } from "vitest";
import { clearWidgets, registerWidget, type WidgetContext } from "../../src/core/registry";
import { renderPage } from "../../src/core/render";
import { History } from "../../src/core/history";
import { deckSlot } from "../../src/core/icons";

describe("renderPage", () => {
  afterEach(() => clearWidgets());

  it("places each widget on the grid inside a card", () => {
    const create = vi.fn(() => ({}));
    registerWidget({
      id: "demo",
      name: "Demo",
      title: () => "demo.sys",
      needs: [],
      defaultSize: { w: 1, h: 1 },
      minSize: { w: 1, h: 1 },
      create,
    });
    const container = document.createElement("div");
    renderPage(
      container,
      { name: "Main", widgets: [{ widget: "demo", x: 2, y: 1, w: 2, h: 1, options: { a: 1 } }] },
      { columns: 4, rows: 2 },
      (options) => ({ options }) as unknown as WidgetContext,
    );
    const card = container.querySelector<HTMLElement>(".card")!;
    expect(card.style.gridColumn).toContain("3 / span 2");
    expect(card.style.gridRow).toContain("2 / span 1");
    expect(card.querySelector(".card__title")!.textContent).toBe("demo.sys");
    expect(create).toHaveBeenCalledOnce();
  });

  it("shows a message for unknown widgets instead of failing", () => {
    const container = document.createElement("div");
    renderPage(
      container,
      { name: "Main", widgets: [{ widget: "missing", x: 0, y: 0, w: 1, h: 1 }] },
      { columns: 4, rows: 2 },
      () => ({}) as WidgetContext,
    );
    expect(container.textContent).toContain('Unknown widget "missing"');
  });

  it("refuses to register the same widget twice", () => {
    const def = { id: "x", name: "X", needs: [], defaultSize: { w: 1, h: 1 }, minSize: { w: 1, h: 1 }, create: () => ({}) };
    registerWidget(def);
    expect(() => registerWidget(def)).toThrow();
  });
});

describe("History", () => {
  it("keeps only the newest values", () => {
    const h = new History(3);
    [1, 2, 3, 4].forEach((v) => h.push(v));
    expect(h.toArray()).toEqual([2, 3, 4]);
  });
});

describe("deckSlot", () => {
  it("gives known icons a fixed color and others a stable one", () => {
    expect(deckSlot("folder")).toBe(1);
    expect(deckSlot("something")).toBe(deckSlot("something"));
    expect(deckSlot(undefined)).toBeGreaterThanOrEqual(1);
  });
});
