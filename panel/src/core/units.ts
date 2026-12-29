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
