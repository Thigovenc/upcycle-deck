import { expect, it } from "vitest";
import type { WidgetContext } from "../../src/core/registry";
import type { AiSession, StreamEvent } from "../../src/core/types";
import { claudeWidget } from "../../src/widgets/claude";

function show(sessions: AiSession[]) {
  let send!: (event: StreamEvent) => void;
  const body = document.createElement("div");
  const connection = { on: (_: string, handler: typeof send) => ((send = handler), () => {}) };
  claudeWidget.create(body, { connection } as unknown as WidgetContext);
  send({ type: "ai.sessions", sessions });
  const rows = [...body.querySelectorAll(".claude__session")];
  return {
    top: body.querySelector("[data-top]")!.textContent,
    rows: rows.map((row) => [...row.children].map((cell) => cell.textContent)),
  };
}

it("shows each session, what it is doing and for how long", () => {
  const { top, rows } = show([
    { name: "<i>Login", state: "busy", seconds: 30 },
    { name: "Docs", state: "idle", seconds: 7300 },
  ]);
  expect(top).toBe("2 open sessions");
  expect(rows).toEqual([
    ["<i>Login", "Working", "now"],
    ["Docs", "Idle", "2 h"],
  ]);
});

it("says when a session waits for the person, and when there is none", () => {
  const { top, rows } = show([{ name: "Login", state: "waiting", seconds: 300 }]);
  expect(top).toBe("1 session needs you");
  expect(rows).toEqual([["Login", "Needs you", "5 min"]]);
  expect(show([]).top).toBe("No open sessions");
});
