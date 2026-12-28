import "./style.css";
import type { PomodoroCommand } from "../../core/api";
import type { WidgetDefinition } from "../../core/registry";
import type { PomodoroState } from "../../core/types";
import { chime } from "./chime";

const NAMES: Record<PomodoroState["phase"], string> = {
  focus: "Focus",
  short_break: "Short break",
  long_break: "Long break",
};

/** 1500000 → "25:00". Rounded up, so it shows 00:00 only when the time is up. */
export function clock(ms: number): string {
  const seconds = Math.max(0, Math.ceil(ms / 1000));
  const two = (n: number) => String(n).padStart(2, "0");
  return `${two(Math.floor(seconds / 60))}:${two(seconds % 60)}`;
}

/** Shows the timer that runs on the PC. Taps only ask; the answer comes back over the stream. */
export const pomodoroWidget: WidgetDefinition = {
  id: "pomodoro",
  name: "Pomodoro",
  title: () => "focus.exe",
  needs: ["pomodoro"],
  defaultSize: { w: 4, h: 2 },
  minSize: { w: 2, h: 2 },
  create(body, ctx) {
    body.innerHTML = `
      <div class="pomodoro">
        <div class="pomodoro__top">
          <span class="pomodoro__phase" data-phase>Waiting for the PC…</span>
          <span class="pomodoro__sessions" data-sessions role="img"></span>
        </div>
        <div class="pomodoro__time" data-time role="timer">--:--</div>
        <div class="pomodoro__track" aria-hidden="true"><div class="pomodoro__fill" data-fill></div></div>
        <div class="pomodoro__buttons">
          <button type="button" class="pomodoro__main" data-main disabled>Start</button>
          <button type="button" data-reset disabled>Reset</button>
          <button type="button" data-skip disabled>Skip</button>
        </div>
      </div>`;
    const find = <T extends HTMLElement>(name: string) => body.querySelector<T>(`[data-${name}]`)!;
    const root = body.querySelector<HTMLElement>(".pomodoro")!;
    const [phase, sessions, time, fill] = ["phase", "sessions", "time", "fill"].map((n) => find(n));
    const [main, reset, skip] = ["main", "reset", "skip"].map((n) => find<HTMLButtonElement>(n));

    let state: PomodoroState | undefined;
    let receivedAt = 0;
    let timer: ReturnType<typeof setInterval> | undefined;

    const tick = () => {
      if (!state) return;
      const passed = state.running ? performance.now() - receivedAt : 0;
      const left = Math.max(0, state.left_ms - passed);
      const text = clock(left);
      if (time.textContent !== text) time.textContent = text;
      fill.style.transform = `scaleX(${1 - left / state.total_ms})`;
    };

    const off = ctx.connection.on("pomodoro", (event) => {
      if (event.type !== "pomodoro") return;
      state = event;
      receivedAt = performance.now();
      root.dataset.phase = event.phase;
      phase.textContent = NAMES[event.phase];
      sessions.setAttribute("aria-label", `${event.done} of ${event.sessions} sessions done`);
      sessions.innerHTML = Array.from({ length: event.sessions }, (_, i) => `<i${i < event.done ? ' class="is-done"' : ""}></i>`).join("");
      const started = event.running || event.left_ms < event.total_ms;
      main.textContent = event.running ? "Pause" : started ? "Resume" : "Start";
      main.disabled = skip.disabled = false;
      reset.disabled = !started;
      clearInterval(timer);
      if (event.running) timer = setInterval(tick, 250);
      tick();
      if (event.finished) {
        chime();
        ctx.toast(event.phase === "focus" ? "The break is over. Ready to focus?" : `Time for a ${NAMES[event.phase].toLowerCase()}!`);
      }
    });

    const ask = (command: PomodoroCommand) =>
      ctx.api.pomodoro(command).catch((err: unknown) => {
        ctx.toast(err instanceof Error ? err.message : "Could not reach the timer", "error");
      });
    main.addEventListener("click", () => void ask(state?.running ? "pause" : "start"));
    reset.addEventListener("click", () => void ask("reset"));
    skip.addEventListener("click", () => void ask("skip"));

    return {
      destroy() {
        off();
        clearInterval(timer);
      },
    };
  },
};
