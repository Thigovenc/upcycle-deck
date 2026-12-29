import { describe, expect, it } from "vitest";
import { type Config, fits, freeSpot, fullUrl, newActionId, type Page, problem, readKeys, withoutAction, writeKeys } from "../src/config";

const grid = { columns: 4, rows: 2 };
const pomodoro = { focus: 25, short_break: 5, long_break: 15 };
const wellness = { water_ml: 2000, break_minutes: 60 };
const processes = { can_end: false };
const page: Page = {
  name: "Main",
  widgets: [
    { widget: "cpu", x: 0, y: 0, w: 2, h: 2 },
    { widget: "button", x: 2, y: 0, w: 1, h: 1, options: { action: "files" } },
  ],
};

describe("fits", () => {
  it("refuses places outside the grid or on top of another widget", () => {
    expect(fits(page, grid, { x: 3, y: 0, w: 1, h: 2 })).toBe(true);
    expect(fits(page, grid, { x: 3, y: 0, w: 2, h: 1 })).toBe(false);
    expect(fits(page, grid, { x: -1, y: 0, w: 1, h: 1 })).toBe(false);
    expect(fits(page, grid, { x: 1, y: 1, w: 1, h: 1 })).toBe(false);
  });

  it("lets a widget overlap where it was itself", () => {
    expect(fits(page, grid, { x: 2, y: 0, w: 2, h: 1 }, 1)).toBe(true);
  });
});

describe("freeSpot", () => {
  it("takes the first place and shrinks when the page is crowded", () => {
    const one = { w: 1, h: 1 };
    expect(freeSpot(page, grid, one, one)).toEqual({ x: 3, y: 0, w: 1, h: 1 });
    expect(freeSpot(page, grid, { w: 2, h: 2 }, one)).toEqual({ x: 3, y: 0, w: 1, h: 1 });
  });

  it("says when there is no room", () => {
    const full: Page = { name: "Full", widgets: [{ widget: "cpu", x: 0, y: 0, w: 4, h: 2 }] };
    expect(freeSpot(full, grid, { w: 1, h: 1 }, { w: 1, h: 1 })).toBeNull();
  });
});

it("makes ids that are readable and unique", () => {
  const actions: Config["actions"] = [{ id: "vs-code", label: "VS Code", type: "app", command: "code" }];
  expect(newActionId("VS Code", actions)).toBe("vs-code-2");
  expect(newActionId("Música!", actions)).toBe("musica");
  expect(newActionId("☕", actions)).toBe("shortcut");
});

it("empties the buttons of a deleted action", () => {
  const config: Config = {
    theme: "retro",
    pomodoro,
    wellness,
    processes,
    layout: { grid, pages: [page] },
    actions: [{ id: "files", label: "Files", type: "app", command: "explorer.exe" }],
  };
  const after = withoutAction(config, "files");
  expect(after.actions).toEqual([]);
  expect(after.layout.pages[0].widgets[1].options).toEqual({});
  expect(config.layout.pages[0].widgets[1].options).toEqual({ action: "files" });
});

it("says which shortcut is not finished", () => {
  const config: Config = { theme: "retro", layout: { grid, pages: [page] }, actions: [], pomodoro, wellness, processes };
  expect(problem({ ...config, pomodoro: { ...pomodoro, focus: 0 } })).toContain("from 1 to 180");
  expect(problem({ ...config, wellness: { ...wellness, water_ml: 0 } })).toContain("250 to 10000 ml");
  expect(problem({ ...config, wellness: { ...wellness, break_minutes: 0.5 } })).toContain("1 to 240 minutes");
  expect(problem(config)).toBeNull();
  expect(problem({ ...config, actions: [{ id: "a", label: "Calc", type: "app", command: " " }] })).toContain('"Calc" needs a program');
  expect(problem({ ...config, actions: [{ id: "a", label: "Site", type: "url", url: "file:///x" }] })).toContain("web address");
  expect(problem({ ...config, actions: [{ id: "a", label: "Site", type: "url", url: "https://x.com" }] })).toBeNull();
  expect(problem({ ...config, actions: [{ id: "a", label: "Mute", type: "keys", keys: "Ctrl+" }] })).toContain("needs a key");
  expect(problem({ ...config, actions: [{ id: "a", label: "Mute", type: "keys", keys: "Ctrl+M" }] })).toBeNull();
});

it("reads and writes keys, also before one is chosen", () => {
  expect(readKeys("shift+ctrl+pageup")).toEqual({ held: ["Ctrl", "Shift"], key: "PageUp" });
  expect(readKeys("")).toEqual({ held: [], key: "" });
  expect(readKeys(writeKeys(["Win", "Ctrl"], ""))).toEqual({ held: ["Ctrl", "Win"], key: "" });
  expect(writeKeys(["Shift", "Ctrl"], "M")).toBe("Ctrl+Shift+M");
});

it("completes web addresses", () => {
  expect(fullUrl(" twitch.tv ")).toBe("https://twitch.tv");
  expect(fullUrl("http://localhost:3000")).toBe("http://localhost:3000");
  expect(fullUrl("")).toBe("");
});
