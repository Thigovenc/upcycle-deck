import { beforeAll, describe, expect, it } from "vitest";
import { getWidget } from "../../../panel/src/core/registry";
import { registerBuiltInWidgets } from "../../../panel/src/widgets";
import { fits, type Page } from "../src/config";
import { pageFrom, TEMPLATES } from "../src/templates";

const usual = { columns: 4, rows: 2 };

beforeAll(registerBuiltInWidgets);

describe.each(TEMPLATES)("template $name", (template) => {
  it("fits the usual grid as it was drawn, with room for every widget", () => {
    const page = pageFrom(template, usual, []);
    expect(page.name).toBe(template.name);
    expect(page.widgets).toEqual(template.widgets.map((widget) => ({ ...widget, options: {} })));
    for (const { widget, w, h } of page.widgets) {
      const { minSize } = getWidget(widget)!;
      expect(w >= minSize.w && h >= minSize.h, widget).toBe(true);
    }
  });

  it.each([{ columns: 6, rows: 3 }, { columns: 2, rows: 2 }, { columns: 1, rows: 1 }])("stays inside a grid of $columns by $rows", (grid) => {
    const { widgets } = pageFrom(template, grid, []);
    const page: Page = { name: "", widgets };
    widgets.forEach((widget, i) => expect(fits(page, grid, widget, i)).toBe(true));
  });
});

it("gives the page a name that is free", () => {
  const study = TEMPLATES.find(({ name }) => name === "Study")!;
  const first = pageFrom(study, usual, []);
  const second = pageFrom(study, usual, [first]);
  expect(second.name).toBe("Study 2");
  expect(pageFrom(study, usual, [first, second]).name).toBe("Study 3");
});
