import "./style.css";
import type { WidgetDefinition } from "../../core/registry";
import type { DayPeriod } from "../../core/types";

const PERIODS: [DayPeriod, string][] = [
  ["morning", "Morning"],
  ["afternoon", "Afternoon"],
  ["evening", "Evening"],
];
const CHECK =
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"><path d="M5 13l5 5L19 7"/></svg>';

/** 2000 → "2 L", 670 → "670 ml" */
export function amount(ml: number): string {
  return ml >= 1000 ? `${Number((ml / 1000).toFixed(2))} L` : `${ml} ml`;
}

/** The day's water, marked off in three parts. The PC keeps the marks and clears them at midnight. */
export const waterWidget: WidgetDefinition = {
  id: "water",
  name: "Water",
  title: () => "water.log",
  needs: ["water"],
  defaultSize: { w: 2, h: 2 },
  minSize: { w: 2, h: 2 },
  create(body, ctx) {
    body.innerHTML = `
      <div class="water">
        <div class="water__top"><span data-goal>Waiting for the PC…</span><span data-count></span></div>
        ${PERIODS.map(
          ([id, name]) => `
        <button type="button" class="push water__part" data-period="${id}" aria-pressed="false" disabled>
          <span class="water__check" aria-hidden="true">${CHECK}</span>
          <span>${name}</span>
          <span class="water__amount"></span>
        </button>`,
        ).join("")}
      </div>`;
    const goal = body.querySelector<HTMLElement>("[data-goal]")!;
    const count = body.querySelector<HTMLElement>("[data-count]")!;
    const buttons = [...body.querySelectorAll<HTMLButtonElement>("[data-period]")];

    const off = ctx.connection.on("water", (event) => {
      if (event.type !== "water") return;
      goal.textContent = `${amount(event.goal_ml)} today`;
      count.textContent = `${event.taken.length}/${PERIODS.length}`;
      const part = Math.round(event.goal_ml / PERIODS.length / 10) * 10;
      for (const button of buttons) {
        button.disabled = false;
        button.setAttribute("aria-pressed", String(event.taken.includes(button.dataset.period as DayPeriod)));
        button.querySelector(".water__amount")!.textContent = `~${amount(part)}`;
      }
    });

    for (const button of buttons) {
      button.addEventListener("click", () => {
        const taken = button.getAttribute("aria-pressed") !== "true";
        ctx.api.markWater(button.dataset.period as DayPeriod, taken).catch((err: unknown) => {
          ctx.toast(err instanceof Error ? err.message : "Could not mark the water", "error");
        });
      });
    }
    return { destroy: off };
  },
};
