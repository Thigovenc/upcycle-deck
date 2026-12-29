export interface Month {
  year: number;
  /** 0 is January, as in `Date`. */
  month: number;
}

export function monthOf(date: Date): Month {
  return { year: date.getFullYear(), month: date.getMonth() };
}

export function addMonths({ year, month }: Month, by: number): Month {
  return monthOf(new Date(year, month + by, 1));
}

/** The days in rows of seven, with `null` outside the month. `firstDay` is how weeks begin: 0 is Sunday. */
export function weeksOf({ year, month }: Month, firstDay: number): (number | null)[] {
  const before = (new Date(year, month, 1).getDay() - firstDay + 7) % 7;
  const days = new Date(year, month + 1, 0).getDate();
  const cells = Array.from({ length: Math.ceil((before + days) / 7) * 7 }, (_, i) => i - before + 1);
  return cells.map((day) => (day >= 1 && day <= days ? day : null));
}

/** The day weeks begin in the phone's region. Older browsers don't know, and get Sunday. */
export function firstDayOfWeek(language: string): number {
  type WeekInfo = { firstDay?: number };
  try {
    const locale = new Intl.Locale(language) as Intl.Locale & { getWeekInfo?(): WeekInfo; weekInfo?: WeekInfo };
    return ((locale.getWeekInfo?.() ?? locale.weekInfo)?.firstDay ?? 7) % 7;
  } catch {
    return 0;
  }
}
