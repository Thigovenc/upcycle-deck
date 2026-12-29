import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { WidgetContext, WidgetInstance } from "../../src/core/registry";
import type { PomodoroState, StreamEvent } from "../../src/core/types";
import { clock } from "../../src/core/clock";
import { pomodoroWidget } from "../../src/widgets/pomodoro/index";

let send: (event: StreamEvent) => void;
let body: HTMLElement;
let widget: WidgetInstance;
const pomodoro = vi.fn(async () => {});
const toast = vi.fn();
const minutes = (n: number) => n * 60_000;
const ready: PomodoroState = {
  type: "pomodoro", phase: "focus", running: false, left_ms: minutes(25), total_ms: minutes(25), done: 0, sessions: 4, finished: false,
};
const time = () => body.querySelector("[role=timer]")!.textContent;
const main = () => body.querySelector<HTMLButtonElement>("[data-main]")!;

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "performance"] });
  pomodoro.mockClear();
  toast.mockClear();
  body = document.createElement("div");
  const connection = { on: (_: string, handler: typeof send) => ((send = handler), () => {}) };
  widget = pomodoroWidget.create(body, { api: { pomodoro }, connection, toast, options: {}, actions: new Map() } as unknown as WidgetContext);
});
afterEach(() => {
  widget.destroy?.();
  vi.useRealTimers();
});

it("writes the time left", () => {
  expect(clock(minutes(25))).toBe("25:00");
  expect(clock(59_001)).toBe("01:00");
  expect(clock(minutes(120))).toBe("120:00");
  expect(clock(-5)).toBe("00:00");
});

it("waits for the PC before offering anything", () => {
  expect(main().disabled).toBe(true);
  send(ready);
  expect(main().disabled).toBe(false);
  expect(time()).toBe("25:00");
});

it("counts down between messages and stops at zero", () => {
  send({ ...ready, running: true });
  vi.advanceTimersByTime(61_000);
  expect(time()).toBe("23:59");
  vi.advanceTimersByTime(minutes(30));
  expect(time()).toBe("00:00");
});

it("asks the PC to start, pause and resume", () => {
  send(ready);
  main().click();
  expect(pomodoro).toHaveBeenLastCalledWith("start");
  send({ ...ready, running: true });
  expect(main().textContent).toBe("Pause");
  main().click();
  expect(pomodoro).toHaveBeenLastCalledWith("pause");
  send({ ...ready, left_ms: minutes(10) });
  expect(main().textContent).toBe("Resume");
});

it("tells when a phase ends, and only then", () => {
  send({ ...ready, phase: "short_break", running: true, done: 1 });
  expect(toast).not.toHaveBeenCalled();
  send({ ...ready, phase: "long_break", running: true, done: 4, finished: true });
  expect(toast).toHaveBeenCalledWith("Time for a long break!");
  expect(body.querySelectorAll(".is-done")).toHaveLength(4);
});
