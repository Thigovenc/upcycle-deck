import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { WidgetContext, WidgetDefinition, WidgetInstance } from "../../src/core/registry";
import type { StreamEvent } from "../../src/core/types";
import { breaksWidget } from "../../src/widgets/breaks";
import { amount, waterWidget } from "../../src/widgets/water";

let send: (event: StreamEvent) => void;
let body: HTMLElement;
let widget: WidgetInstance | undefined;
const api = { markWater: vi.fn(async () => {}), restartBreak: vi.fn(async () => {}) };
const toast = vi.fn();
const minutes = (n: number) => n * 60_000;

function show(definition: WidgetDefinition): void {
  body = document.createElement("div");
  const connection = { on: (_: string, handler: typeof send) => ((send = handler), () => {}) };
  widget = definition.create(body, { api, connection, toast, options: {}, actions: new Map() } as unknown as WidgetContext);
}

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "performance"] });
  vi.clearAllMocks();
});
afterEach(() => {
  widget?.destroy?.();
  widget = undefined;
  vi.useRealTimers();
});

describe("water", () => {
  const part = (id: string) => body.querySelector<HTMLButtonElement>(`[data-period=${id}]`)!;

  it("writes amounts the way people say them", () => {
    expect(["2 L", "2.25 L", "670 ml"]).toEqual([2000, 2250, 670].map(amount));
  });

  it("marks a part of the day and takes the mark back", () => {
    show(waterWidget);
    expect(part("morning").disabled).toBe(true);
    send({ type: "water", goal_ml: 2000, taken: [] });
    expect(part("morning").textContent).toContain("~670 ml");
    part("morning").click();
    expect(api.markWater).toHaveBeenLastCalledWith("morning", true);
    // Only the answer from the PC changes the mark.
    expect(part("morning").getAttribute("aria-pressed")).toBe("false");
    send({ type: "water", goal_ml: 2000, taken: ["morning"] });
    expect(part("morning").getAttribute("aria-pressed")).toBe("true");
    part("morning").click();
    expect(api.markWater).toHaveBeenLastCalledWith("morning", false);
  });
});

describe("breaks", () => {
  const time = () => body.querySelector("[role=timer]")!.textContent;

  it("counts down, then waits for the person to get up", () => {
    show(breaksWidget);
    send({ type: "breaks", left_ms: minutes(60), total_ms: minutes(60), finished: false });
    vi.advanceTimersByTime(minutes(1));
    expect(time()).toBe("59:00");
    vi.advanceTimersByTime(minutes(80));
    expect(time()).toBe("00:00");
    expect(body.textContent).toContain("Time to get up");
    expect(toast).not.toHaveBeenCalled();
    send({ type: "breaks", left_ms: 0, total_ms: minutes(60), finished: true });
    expect(toast).toHaveBeenCalledTimes(1);
    body.querySelector("button")!.click();
    expect(api.restartBreak).toHaveBeenCalled();
  });
});
