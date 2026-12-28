import { beforeEach, expect, it, vi } from "vitest";
import type { WidgetContext, WidgetDefinition } from "../core/registry";
import type { StreamEvent } from "../core/types";
import { disksWidget } from "./disks";
import { memoryWidget } from "./memory";
import { networkWidget } from "./network";

const GB = 1024 ** 3;
let send: (event: StreamEvent) => void;

function show(definition: WidgetDefinition): HTMLElement {
  const body = document.createElement("div");
  const connection = { on: (_: string, handler: typeof send) => ((send = handler), () => {}) };
  definition.create(body, { connection } as unknown as WidgetContext);
  return body;
}

beforeEach(() => {
  vi.stubGlobal("ResizeObserver", class {
    observe() {}
    disconnect() {}
  });
});

it("shows how much memory is in use", () => {
  const body = show(memoryWidget);
  send({ type: "stats.memory", used: 8 * GB, total: 32 * GB });
  expect(body.textContent!.replace(/\s+/g, " ")).toContain("25% 8.0 GB of 32.0 GB");
});

it("lists the disks and warns about a full one", () => {
  const body = show(disksWidget);
  const full = { name: "<b>D:", used: 95 * GB, total: 100 * GB };
  send({ type: "stats.disks", disks: [{ name: "C:", used: 60 * GB, total: 200 * GB }, full] });
  const [c, d] = [...body.querySelectorAll("li")];
  expect(c.textContent).toContain("140 GB free");
  expect(c.classList.contains("is-full")).toBe(false);
  expect(d.classList.contains("is-full")).toBe(true);
  expect(d.querySelector(".disks__name")!.textContent).toBe("<b>D:");
});

it("shows both directions and the peak of the network", () => {
  const body = show(networkWidget);
  send({ type: "stats.network", down: 5 * 1024 ** 2, up: 2048 });
  send({ type: "stats.network", down: 1024 ** 2 * 1.5, up: 300 * 1024 });
  const text = body.textContent!.replace(/\s+/g, " ");
  expect(text).toContain("1.5MB/s ↑ 300 KB/s");
  expect(text).toContain("peak 5.0 MB/s");
});
