import "./style.css";
import type { WidgetDefinition } from "../../core/registry";
import type { AiSession } from "../../core/types";
import { duration } from "../../core/units";

const STATES: Record<AiSession["state"], string> = { waiting: "Needs you", busy: "Working", idle: "Idle" };

/** The open sessions of Claude Code: which ones are working and which ones wait for the person. */
export const claudeWidget: WidgetDefinition = {
  id: "claude",
  name: "Claude Code",
  title: () => "claude.exe",
  needs: ["ai.sessions"],
  defaultSize: { w: 2, h: 2 },
  minSize: { w: 2, h: 1 },
  create(body, ctx) {
    body.innerHTML = `
      <div class="claude">
        <div class="claude__top" data-top>Waiting for the PC…</div>
        <div class="claude__list" data-list></div>
      </div>`;
    const top = body.querySelector<HTMLElement>("[data-top]")!;
    const list = body.querySelector<HTMLElement>("[data-list]")!;

    const row = (session: AiSession) => {
      const el = document.createElement("div");
      el.className = "claude__session";
      el.dataset.state = session.state;
      el.innerHTML = `<span class="claude__name"></span><span class="tag"></span><span class="claude__time"></span>`;
      const [name, state, time] = el.children;
      name.textContent = session.name;
      state.textContent = STATES[session.state];
      time.textContent = duration(session.seconds);
      return el;
    };

    const off = ctx.connection.on("ai.sessions", (event) => {
      if (event.type !== "ai.sessions") return;
      const { sessions } = event;
      const waiting = sessions.filter((s) => s.state === "waiting").length;
      if (sessions.length === 0) top.textContent = "No open sessions";
      else if (waiting > 0) top.textContent = waiting === 1 ? "1 session needs you" : `${waiting} sessions need you`;
      else top.textContent = sessions.length === 1 ? "1 open session" : `${sessions.length} open sessions`;
      list.replaceChildren(...sessions.map(row));
    });
    return { destroy: off };
  },
};
