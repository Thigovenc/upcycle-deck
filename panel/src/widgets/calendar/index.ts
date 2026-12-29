import "./style.css";
import type { WidgetDefinition } from "../../core/registry";
import type { CalendarEvent } from "../../core/types";
import { dayKey, dayName, nextEvent } from "./events";
import { addMonths, firstDayOfWeek, type Month, monthOf, weeksOf } from "./month";

const MONTHS = "January February March April May June July August September October November December".split(" ");
const DAYS = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

const same = (a: Month, b: Month) => a.year === b.year && a.month === b.month;

/**
 * A month at a time, with today marked. The date is the phone's own. With a calendar connected on the PC,
 * days with events have a dot, tapping one lists them, and the next event is always at the bottom.
 */
export const calendarWidget: WidgetDefinition = {
  id: "calendar",
  name: "Calendar",
  title: () => "calendar.exe",
  needs: ["calendar"],
  defaultSize: { w: 2, h: 2 },
  minSize: { w: 2, h: 2 },
  create(body, ctx) {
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
        <button type="button" class="calendar__next" data-next hidden></button>
      </div>
      <div class="calendar" data-day hidden>
        <button type="button" class="calendar__back" data-back aria-label="Back to the month"></button>
        <div class="calendar__events" data-events></div>
      </div>`;
    const title = body.querySelector<HTMLElement>("[data-month]")!;
    const days = body.querySelector<HTMLElement>("[data-days]")!;
    const next = body.querySelector<HTMLButtonElement>("[data-next]")!;
    const [monthView, dayView] = body.querySelectorAll<HTMLElement>(".calendar");
    const back = body.querySelector<HTMLElement>("[data-back]")!;
    const list = body.querySelector<HTMLElement>("[data-events]")!;
    let events: CalendarEvent[] | null = null;
    let openDay = "";
    let today = new Date();
    let shown = monthOf(today);

    const draw = () => {
      title.textContent = `${MONTHS[shown.month]} ${shown.year}`;
      const current = same(shown, monthOf(today));
      const busy = new Set(events?.map((e) => e.day));
      days.innerHTML = weeksOf(shown, firstDay)
        .map((day) => {
          const mark = current && day === today.getDate() ? ' class="is-today" aria-current="date"' : "";
          const key = day && dayKey(new Date(shown.year, shown.month, day));
          if (key && busy.has(key)) return `<button type="button" data-open="${key}"${mark}>${day}</button>`;
          return `<span${mark}>${day ?? ""}</span>`;
        })
        .join("");
    };
    draw();

    const line = (event: CalendarEvent, when: string) => {
      const el = document.createElement("div");
      el.className = "calendar__event";
      el.innerHTML = "<span></span><span></span>";
      el.children[0].textContent = when;
      el.children[1].textContent = event.title;
      return el;
    };
    const drawNext = () => {
      next.hidden = events === null;
      const event = events && nextEvent(events, new Date());
      const when = event ? [dayName(event.day, new Date()), event.time].filter(Boolean).join(" ") : "";
      next.disabled = !event;
      next.dataset.open = event?.day ?? "";
      next.replaceChildren(event ? line(event, when) : "Nothing coming up");
    };
    const drawDay = () => {
      const [year, month, day] = openDay.split("-").map(Number);
      back.textContent = openDay && `‹ ${day} ${MONTHS[month - 1]} ${year}`;
      const ofDay = events?.filter((e) => e.day === openDay) ?? [];
      list.replaceChildren(...ofDay.map((e) => line(e, e.time ?? "All day")));
      dayView.hidden = ofDay.length === 0;
      monthView.hidden = !dayView.hidden;
    };
    const open = (day: string) => {
      openDay = day;
      drawDay();
    };
    monthView.addEventListener("click", (e) => {
      const day = (e.target as Element).closest<HTMLElement>("[data-open]")?.dataset.open;
      if (day) open(day);
    });
    back.addEventListener("click", () => open(""));
    const off = ctx.connection.on("calendar", (event) => {
      if (event.type !== "calendar") return;
      events = event.events;
      draw();
      drawNext();
      drawDay();
    });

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
      drawNext();
      if (now.toDateString() === today.toDateString()) return;
      if (same(shown, monthOf(today))) shown = monthOf(now);
      today = now;
      draw();
    }, 10_000);
    return {
      destroy() {
        clearInterval(timer);
        off();
      },
    };
  },
};
