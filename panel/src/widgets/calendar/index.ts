import "./style.css";
import type { WidgetDefinition } from "../../core/registry";
import { addMonths, firstDayOfWeek, type Month, monthOf, weeksOf } from "./month";

const MONTHS = "January February March April May June July August September October November December".split(" ");
const DAYS = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

const same = (a: Month, b: Month) => a.year === b.year && a.month === b.month;

/** A month at a time, with today marked. The date is the phone's own. */
export const calendarWidget: WidgetDefinition = {
  id: "calendar",
  name: "Calendar",
  title: () => "calendar.exe",
  needs: [],
  defaultSize: { w: 2, h: 2 },
  minSize: { w: 2, h: 2 },
  create(body) {
    const firstDay = firstDayOfWeek(navigator.language);
    const names = DAYS.map((_, i) => `<span class="calendar__name">${DAYS[(i + firstDay) % 7]}</span>`).join("");
    body.innerHTML = `
      <div class="calendar">
        <div class="calendar__top">
          <button type="button" class="calendar__turn" data-turn="-1" aria-label="Previous month">‹</button>
          <button type="button" class="calendar__month" data-month aria-label="Back to this month"></button>
          <button type="button" class="calendar__turn" data-turn="1" aria-label="Next month">›</button>
        </div>
        <div class="calendar__days">${names}</div>
        <div class="calendar__days calendar__days--numbers" data-days></div>
      </div>`;
    const title = body.querySelector<HTMLElement>("[data-month]")!;
    const days = body.querySelector<HTMLElement>("[data-days]")!;
    let today = new Date();
    let shown = monthOf(today);

    const draw = () => {
      title.textContent = `${MONTHS[shown.month]} ${shown.year}`;
      const current = same(shown, monthOf(today));
      days.innerHTML = weeksOf(shown, firstDay)
        .map((day) => {
          const mark = current && day === today.getDate() ? ' class="is-today" aria-current="date"' : "";
          return `<span${mark}>${day ?? ""}</span>`;
        })
        .join("");
    };
    draw();

    for (const button of body.querySelectorAll<HTMLElement>("[data-turn]")) {
      button.addEventListener("click", () => {
        shown = addMonths(shown, Number(button.dataset.turn));
        draw();
      });
    }
    title.addEventListener("click", () => {
      shown = monthOf(today);
      draw();
    });
    // A panel stays open for days, so it notices midnight by itself.
    const timer = setInterval(() => {
      const now = new Date();
      if (now.toDateString() === today.toDateString()) return;
      if (same(shown, monthOf(today))) shown = monthOf(now);
      today = now;
      draw();
    }, 10_000);
    return { destroy: () => clearInterval(timer) };
  },
};
