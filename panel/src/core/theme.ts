import eink from "../themes/eink/theme.json";
import minimal from "../themes/minimal/theme.json";
import modern from "../themes/modern/theme.json";
import retro from "../themes/retro/theme.json";
import terminal from "../themes/terminal/theme.json";

/** What a theme decides about the card frame. Read from each theme's theme.json. */
export interface ThemeInfo {
  id: string;
  name: string;
  colorScheme: "light" | "dark";
  card: { titleBar: boolean; windowControls: boolean };
  motion: "full" | "reduced" | "none";
}

const themes = new Map([retro, modern, terminal, minimal, eink].map((theme) => [theme.id, theme as ThemeInfo]));
const STORAGE_KEY = "upcycle.theme";

export function applyTheme(id: string): ThemeInfo {
  const theme = themes.get(id) ?? (retro as ThemeInfo);
  const root = document.documentElement;
  root.dataset.theme = theme.id;
  root.dataset.titlebar = String(theme.card.titleBar);
  root.dataset.windowControls = String(theme.card.windowControls);
  root.dataset.motion = theme.motion;
  root.style.colorScheme = theme.colorScheme;
  try {
    localStorage.setItem(STORAGE_KEY, theme.id);
  } catch {
    // Storage can be turned off; the panel just starts in Retro next time.
  }
  return theme;
}

/** Used until the PC says which theme it wants, so the panel doesn't flash another one. */
export function startWithLastTheme(): void {
  let last: string | null = null;
  try {
    last = localStorage.getItem(STORAGE_KEY);
  } catch {
    // Same as never having opened the panel.
  }
  applyTheme(last ?? retro.id);
}

/** Reads a token for canvas drawing, which cannot use CSS variables directly. */
export function token(el: Element, name: string, fallback = ""): string {
  return getComputedStyle(el).getPropertyValue(name).trim() || fallback;
}
