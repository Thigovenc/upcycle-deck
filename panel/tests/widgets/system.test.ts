import { beforeEach, expect, it, vi } from "vitest";
import type { WidgetContext, WidgetDefinition } from "../../src/core/registry";
import type { StreamEvent } from "../../src/core/types";
import { cpuWidget } from "../../src/widgets/cpu";
import { disksWidget } from "../../src/widgets/disks";
import { gpuWidget } from "../../src/widgets/gpu";
import { memoryWidget } from "../../src/widgets/memory";
import { networkWidget } from "../../src/widgets/network";
import { pingWidget } from "../../src/widgets/ping";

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

it("shows the graphics card, with or without its temperature", () => {
  const body = show(gpuWidget);
  const gpu = { name: "Card", usage: 41.6, memory_used: 2 * GB, memory_total: 8 * GB, temperature: 51.6 };
  send({ type: "stats.gpu", gpu });
  expect(body.textContent!.replace(/\s+/g, " ")).toContain("42% 52 °C 2.0 GB of 8.0 GB · Card");
  send({ type: "stats.gpu", gpu: { ...gpu, temperature: null } });
  expect(body.querySelector<HTMLElement>("[data-extra]")!.hidden).toBe(true);
  send({ type: "stats.gpu", gpu: null });
  expect(body.textContent).toContain("No graphics card");
});

it("shows the temperature of the processor when the PC knows it", () => {
  const body = show(cpuWidget);
  const tag = () => body.querySelector("[data-extra]")!.textContent;
  send({ type: "stats.cpu", name: "CPU", usage: 5, cores: [5, 5] });
  expect(tag()).toBe("2 cores");
  send({ type: "stats.cpu", name: "CPU", usage: 5, cores: [5, 5], temperature: 61 });
  expect(tag()).toBe("61 °C");
});

it("shows the ping, its peak and when nobody answers", () => {
  const body = show(pingWidget);
  const text = () => body.textContent!.replace(/\s+/g, " ");
  send({ type: "stats.ping", server: "1.1.1.1", ms: 80 });
  send({ type: "stats.ping", server: "1.1.1.1", ms: 0 });
  expect(text()).toContain("<1ms");
  expect(text()).toContain("peak 80 ms");
  send({ type: "stats.ping", server: "1.1.1.1", ms: null });
  expect(text()).toContain("No answer from 1.1.1.1");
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
