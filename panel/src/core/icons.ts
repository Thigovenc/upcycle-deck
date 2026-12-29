/** Built-in icon set for deck buttons. Drawn with currentColor so themes control the color. */
const paths: Record<string, string> = {
  folder: '<path d="M3 7h6l2 2h10v9H3z"/>',
  chart: '<path d="M5 19V11M12 19V5M19 19v-6"/>',
  calculator: '<rect x="5" y="3" width="14" height="18" rx="2"/><path d="M8 7h8M8 12h.01M12 12h.01M16 12h.01M8 16h.01M12 16h.01M16 16h.01"/>',
  globe: '<circle cx="12" cy="12" r="9"/><ellipse cx="12" cy="12" rx="4" ry="9"/><path d="M3 12h18"/>',
  terminal: '<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M7 10l3 2-3 2M12 15h5"/>',
  play: '<path d="M7 5l10 7-10 7z"/>',
  keyboard: '<rect x="2" y="6" width="20" height="12" rx="2"/><path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M8 14h8"/>',
  mic: '<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5 11a7 7 0 0 0 14 0M12 18v3"/>',
  app: '<rect x="5" y="5" width="14" height="14" rx="3"/>',
};

/** The mark inside a `.check`. */
export const CHECK =
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"><path d="M5 13l5 5L19 7"/></svg>';

/** What a button can use; `app` is the fallback for the rest. */
export const iconNames = Object.keys(paths);

export function iconSvg(name: string | undefined): string {
  const body = paths[name ?? ""] ?? paths.app;
  return `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${body}</svg>`;
}

/** Deck tile color slot (1–6) for an icon, so each kind of button keeps its color across themes. */
export function deckSlot(name: string | undefined): number {
  const fixed: Record<string, number> = { folder: 1, chart: 2, calculator: 3, globe: 4, terminal: 5, play: 6 };
  if (name && fixed[name]) return fixed[name];
  let hash = 0;
  for (const ch of name ?? "") hash = (hash * 31 + ch.charCodeAt(0)) >>> 0;
  return (hash % 6) + 1;
}
