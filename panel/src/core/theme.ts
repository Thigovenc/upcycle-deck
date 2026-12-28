/** What a theme decides about the card frame. Mirrors each theme's theme.json. */
export interface ThemeInfo {
  id: string;
  name: string;
  colorScheme: "light" | "dark";
  card: { titleBar: boolean; windowControls: boolean };
  motion: "full" | "reduced" | "none";
}

const themes: Record<string, ThemeInfo> = {
  retro: {
    id: "retro",
    name: "Retro",
    colorScheme: "light",
    card: { titleBar: true, windowControls: true },
    motion: "full",
  },
};

export function applyTheme(id: string): ThemeInfo {
  const theme = themes[id] ?? themes.retro;
  const root = document.documentElement;
  root.dataset.theme = theme.id;
  root.dataset.titlebar = String(theme.card.titleBar);
  root.dataset.windowControls = String(theme.card.windowControls);
  root.dataset.motion = theme.motion;
  root.style.colorScheme = theme.colorScheme;
  return theme;
}

/** Reads a token for canvas drawing, which cannot use CSS variables directly. */
export function token(el: Element, name: string, fallback = ""): string {
  return getComputedStyle(el).getPropertyValue(name).trim() || fallback;
}
