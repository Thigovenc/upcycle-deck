import type { CalendarEvent } from "../../core/types";

const SHORT = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split(" ");
const two = (n: number) => String(n).padStart(2, "0");

/** "2026-12-31", as the PC writes days. Not `toISOString`, which gives the day in London. */
export function dayKey(date: Date): string {
  return `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
}

/** The first event that didn't start yet. The ones that take the whole day count until it ends. */
export function nextEvent(events: CalendarEvent[], now: Date): CalendarEvent | undefined {
  const today = dayKey(now);
  const time = `${two(now.getHours())}:${two(now.getMinutes())}`;
  return events.find((e) => e.day > today || (e.day === today && (e.time === null || e.time >= time)));
}

/** "Today", "Tomorrow" or "31 Dec". */
export function dayName(day: string, now: Date): string {
  if (day === dayKey(now)) return "Today";
  if (day === dayKey(new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1))) return "Tomorrow";
  const [, month, date] = day.split("-").map(Number);
  return `${date} ${SHORT[month - 1]}`;
}
