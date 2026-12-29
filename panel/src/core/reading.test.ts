import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { drawAreaChart } from "./chart";
import { createReading } from "./reading";
import { applyTheme } from "./theme";

vi.mock("./chart", () => ({ drawAreaChart: vi.fn() }));

const draws = () => vi.mocked(drawAreaChart).mock.calls.length;

beforeEach(() => {
  vi.useFakeTimers();
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  vi.mocked(drawAreaChart).mockClear();
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

function pushFor(seconds: number, reading: ReturnType<typeof createReading>): void {
  for (let i = 0; i < seconds; i++) {
    reading.push(50, 100);
    vi.advanceTimersByTime(1000);
  }
}

it("draws the chart on every reading", () => {
  applyTheme("retro");
  pushFor(20, createReading(document.createElement("div")));
  expect(draws()).toBe(20);
});

it("draws it every 10 seconds in a theme without motion, and at once when the theme changes", () => {
  applyTheme("eink");
  const reading = createReading(document.createElement("div"));
  pushFor(20, reading);
  expect(draws()).toBe(2);
  applyTheme("retro");
  pushFor(1, reading);
  applyTheme("eink");
  pushFor(1, reading);
  expect(draws()).toBe(4);
});
