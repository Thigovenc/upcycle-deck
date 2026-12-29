const UNITS = ["KB", "MB", "GB", "TB"];

/** 16_500_000_000 → ["15.4", "GB"]. Counts by 1024, like Windows does. */
export function size(bytes: number): [value: string, unit: string] {
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1000 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return [unit === 0 || value >= 100 ? value.toFixed(0) : value.toFixed(1), UNITS[unit]];
}

/** Nothing when the PC doesn't know the temperature. */
export function degrees(celsius: number | null | undefined): string | undefined {
  return celsius == null ? undefined : `${celsius.toFixed(0)} °C`;
}

/** For how long something has been like that, in its largest unit: "now", "5 min", "2 h", "3 d". */
export function duration(seconds: number): string {
  if (seconds < 60) return "now";
  if (seconds < 3600) return `${Math.floor(seconds / 60)} min`;
  if (seconds < 86_400) return `${Math.floor(seconds / 3600)} h`;
  return `${Math.floor(seconds / 86_400)} d`;
}
