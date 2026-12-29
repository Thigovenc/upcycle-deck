import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { WidgetContext, WidgetInstance } from "../core/registry";
import type { StreamEvent, Task } from "../core/types";
import { calendarWidget } from "./calendar";
import { firstDayOfWeek, weeksOf } from "./calendar/month";
import { tasksWidget } from "./tasks";

let widget: WidgetInstance | undefined;
beforeEach(() => void vi.useFakeTimers());
afterEach(() => {
  widget?.destroy?.();
  widget = undefined;
  vi.useRealTimers();
});

it("lists open tasks first and marks them", () => {
  let send!: (event: StreamEvent) => void;
  const markTask = vi.fn(async () => {});
  const body = document.createElement("div");
  const connection = { on: (_: string, handler: typeof send) => ((send = handler), () => {}) };
  widget = tasksWidget.create(body, { connection, api: { markTask } } as unknown as WidgetContext);
  const show = (tasks: Task[]) => {
    send({ type: "tasks", tasks });
    return [...body.querySelectorAll("button")];
  };

  const rows = show([
    { id: 1, text: "Old", done: true },
    { id: 2, text: "<b>New", done: false },
  ]);
  expect(rows.map((r) => r.textContent)).toEqual(["<b>New", "Old"]);
  expect(body.textContent).toContain("1 to do");
  rows[0].click();
  rows[1].click();
  expect(markTask.mock.calls).toEqual([[2, true], [1, false]]);
  show([{ id: 1, text: "Old", done: true }]);
  expect(body.textContent).toContain("All done!");
  show([]);
  expect(body.textContent).toContain("Write them on the PC");
});

it("puts the days under the right names", () => {
  // March 2026 begins on a Sunday; February has exactly four weeks.
  expect(weeksOf({ year: 2026, month: 1 }, 0)).toHaveLength(28);
  expect(weeksOf({ year: 2026, month: 2 }, 0).slice(0, 2)).toEqual([1, 2]);
  expect(weeksOf({ year: 2026, month: 2 }, 1).slice(0, 8)).toEqual([null, null, null, null, null, null, 1, 2]);
  expect(weeksOf({ year: 2028, month: 1 }, 0).filter(Boolean)).toHaveLength(29);
  expect(firstDayOfWeek("not a language")).toBe(0);
});

it("turns the pages and notices a new day", () => {
  vi.setSystemTime(new Date(2026, 11, 31, 23, 59, 55));
  const body = document.createElement("div");
  widget = calendarWidget.create(body, {} as WidgetContext);
  const title = () => body.querySelector("[data-month]")!.textContent;
  const today = () => body.querySelector(".is-today")?.textContent;
  const click = (label: string) => body.querySelector<HTMLElement>(`[aria-label="${label}"]`)!.click();
  expect([title(), today()]).toEqual(["December 2026", "31"]);
  click("Next month");
  expect([title(), today()]).toEqual(["January 2027", undefined]);
  click("Back to this month");
  vi.advanceTimersByTime(10_000);
  expect([title(), today()]).toEqual(["January 2027", "1"]);
});
