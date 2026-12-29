import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { WidgetContext, WidgetInstance } from "../../src/core/registry";
import type { CalendarEvent, StreamEvent, Task } from "../../src/core/types";
import { calendarWidget } from "../../src/widgets/calendar";
import { firstDayOfWeek, weeksOf } from "../../src/widgets/calendar/month";
import { tasksWidget } from "../../src/widgets/tasks";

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

function calendar() {
  let send!: (event: StreamEvent) => void;
  const body = document.createElement("div");
  const connection = { on: (_: string, handler: typeof send) => ((send = handler), () => {}) };
  widget = calendarWidget.create(body, { connection } as unknown as WidgetContext);
  const show = (events: CalendarEvent[] | null) => send({ type: "calendar", events });
  const text = (what: string) => body.querySelector(what)!.textContent;
  const visible = (what: string) => !body.querySelector<HTMLElement>(what)!.hidden;
  return { body, show, text, visible };
}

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
  const { body } = calendar();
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

it("shows the next event and the events of a day", () => {
  vi.setSystemTime(new Date(2026, 11, 30, 10, 0));
  const { body, show, text, visible } = calendar();
  expect(visible("[data-next]")).toBe(false);
  show([
    { day: "2026-12-30", time: "09:00", title: "Over" },
    { day: "2026-12-31", time: null, title: "<b>Party" },
    { day: "2026-12-31", time: "14:30", title: "Dentist" },
    { day: "2027-01-02", time: "08:00", title: "Trip" },
  ]);
  expect(text("[data-next]")).toBe("Tomorrow<b>Party");
  const marked = [...body.querySelectorAll("[data-days] [data-open]")].map((d) => d.textContent);
  expect(marked).toEqual(["30", "31"]);

  body.querySelector<HTMLElement>('[data-open="2026-12-31"]')!.click();
  expect([visible("[data-day]"), text("[data-back]")]).toEqual([true, "‹ 31 December 2026"]);
  const rows = [...body.querySelectorAll("[data-events] > *")].map((row) => row.textContent);
  expect(rows).toEqual(["All day<b>Party", "14:30Dentist"]);
  body.querySelector<HTMLElement>("[data-back]")!.click();
  expect(visible("[data-day]")).toBe(false);

  vi.setSystemTime(new Date(2026, 11, 31, 23, 50));
  vi.advanceTimersByTime(10_000);
  expect(text("[data-next]")).toBe("Today<b>Party");
  vi.setSystemTime(new Date(2027, 0, 2, 8, 1));
  vi.advanceTimersByTime(10_000);
  expect(text("[data-next]")).toBe("Nothing coming up");
  show(null);
  expect(visible("[data-next]")).toBe(false);
  expect(body.querySelectorAll("[data-days] [data-open]")).toHaveLength(0);
});
