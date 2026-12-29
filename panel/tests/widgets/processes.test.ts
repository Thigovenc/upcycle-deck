import { expect, it, vi } from "vitest";
import type { WidgetContext } from "../../src/core/registry";
import type { StreamEvent } from "../../src/core/types";
import { processesWidget } from "../../src/widgets/processes";

const MB = 1024 ** 2;

function show(endProgram = vi.fn(async (_: string) => {})) {
  let send!: (event: StreamEvent) => void;
  const body = document.createElement("div");
  const toast = vi.fn();
  const connection = { on: (_: string, handler: typeof send) => ((send = handler), () => {}) };
  processesWidget.create(body, { connection, toast, api: { endProgram } } as unknown as WidgetContext);
  send({
    type: "stats.processes",
    programs: [
      { name: "<i>game", usage: 41.6, memory: 2048 * MB, can_end: true },
      { name: "svchost", usage: 0.3, memory: 300 * MB, can_end: false },
    ],
  });
  const rows = [...body.querySelectorAll<HTMLButtonElement>(".processes__row")];
  const click = (what: string) => body.querySelector<HTMLButtonElement>(what)!.click();
  const asking = () => !body.querySelector<HTMLElement>(".processes__ask")!.hidden;
  return { rows, click, asking, toast, endProgram, body };
}

it("shows the processor and the memory of each program", () => {
  const { rows } = show();
  const texts = rows.map((row) => [...row.children].map((cell) => cell.textContent));
  expect(texts[0]).toEqual(["<i>game", "42%", "2.0 GB", "×"]);
  expect(texts[1]).toEqual(["svchost", "0.3%", "300 MB", ""]);
  expect(texts[2]).toEqual(["", "", "", ""]);
  expect(rows.map((row) => row.disabled)).toEqual([false, true, true, true, true]);
});

it("ends a program only after asking", async () => {
  const { rows, click, asking, endProgram, toast, body } = show();
  rows[0].click();
  expect(asking()).toBe(true);
  expect(body.querySelector(".processes__question")!.textContent).toBe("End <i>game?");
  click("[data-cancel]");
  expect(asking()).toBe(false);
  expect(endProgram).not.toHaveBeenCalled();

  rows[0].click();
  click("[data-end]");
  await vi.waitFor(() => expect(asking()).toBe(false));
  expect(endProgram).toHaveBeenCalledExactlyOnceWith("<i>game");
  expect(toast).toHaveBeenCalledWith("<i>game was ended");
});

it("says why a program was not ended", async () => {
  const { rows, click, toast } = show(vi.fn(async () => Promise.reject(new Error("The PC did not let it"))));
  rows[0].click();
  click("[data-end]");
  await vi.waitFor(() => expect(toast).toHaveBeenCalledWith("The PC did not let it", "error"));
});
