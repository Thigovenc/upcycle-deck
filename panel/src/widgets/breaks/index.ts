import "./style.css";
import { chime } from "../../core/chime";
import { clock } from "../../core/clock";
import type { WidgetDefinition } from "../../core/registry";
import type { BreaksState } from "../../core/types";

/** Counts the time sitting and says when to get up. The PC does the counting. */
export const breaksWidget: WidgetDefinition = {
  id: "breaks",
  name: "Breaks",
  title: () => "stretch.exe",
  needs: ["breaks"],
  defaultSize: { w: 2, h: 2 },
  minSize: { w: 2, h: 2 },
  create(body, ctx) {
    body.innerHTML = `
      <div class="breaks">
        <div class="breaks__label" data-label>Waiting for the PC…</div>
        <div class="breaks__time" data-time role="timer">--:--</div>
        <div class="meter" aria-hidden="true"><div class="meter__fill" data-fill></div></div>
        <button type="button" class="push push--main" disabled>I got up</button>
      </div>`;
    const root = body.querySelector<HTMLElement>(".breaks")!;
    const label = body.querySelector<HTMLElement>("[data-label]")!;
    const time = body.querySelector<HTMLElement>("[data-time]")!;
    const fill = body.querySelector<HTMLElement>("[data-fill]")!;
    const button = body.querySelector("button")!;

    let state: BreaksState | undefined;
    let receivedAt = 0;

    const tick = () => {
      if (!state) return;
      const left = Math.max(0, state.left_ms - (performance.now() - receivedAt));
      const due = left === 0;
      const text = clock(left);
      if (time.textContent !== text) time.textContent = text;
      const words = due ? "Time to get up and stretch!" : "Get up in";
      if (label.textContent !== words) label.textContent = words;
      root.classList.toggle("is-due", due);
      fill.style.transform = `scaleX(${1 - left / state.total_ms})`;
    };
    const timer = setInterval(tick, 250);

    const off = ctx.connection.on("breaks", (event) => {
      if (event.type !== "breaks") return;
      state = event;
      receivedAt = performance.now();
      button.disabled = false;
      tick();
      if (event.finished) {
        chime();
        ctx.toast("Time to get up and stretch!");
      }
    });
    button.addEventListener("click", () => {
      ctx.api.restartBreak().catch((err: unknown) => {
        ctx.toast(err instanceof Error ? err.message : "Could not reach the timer", "error");
      });
    });

    return {
      destroy() {
        off();
        clearInterval(timer);
      },
    };
  },
};
