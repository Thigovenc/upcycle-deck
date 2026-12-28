# Themes

Upcycle Deck ships with five themes. Each theme is a folder in this directory, and adding one never requires changing a widget.

| Theme | Look | Good for |
| --- | --- | --- |
| **Retro** (default) | Cream windows with colored title bars, thick outlines, hard shadows | The project's identity |
| **Modern** | Dark, rounded cards, vivid accents, soft glow on charts | A sleek desk setup |
| **Terminal** | Green on black, monospace everywhere, optional CRT scanlines | Developers and nostalgia |
| **Minimal** | Light and clean, almost no borders, big numbers | Reading at a glance |
| **E-ink** | Black and white, high contrast, no animations, slow refresh | Very old phones, worn screens, low power |

## How a theme works

Widgets never pick colors, fonts or borders themselves. They only use **design tokens** (CSS variables) and the **card frame** provided by the panel core. A theme gives those tokens their values and decides how the card frame looks.

```
themes/
  <your-theme>/
    theme.json    Name, author, card frame options, motion level, fonts
    tokens.css    Values for every token listed below
    chrome.css    Optional: extra styling for the card frame and effects
    fonts/        Optional: font files the theme needs (with their licenses)
    preview.png   Screenshot of the System page, shown in the editor's theme picker
```

### theme.json

```json
{
  "id": "terminal",
  "name": "Terminal",
  "author": "your-github-handle",
  "colorScheme": "dark",
  "card": { "titleBar": true, "windowControls": false },
  "motion": "full",
  "fonts": ["Space Mono"]
}
```

- `colorScheme`: `light` or `dark`.
- `card.titleBar`: show the widget name in a title bar (Retro, Terminal) or as a small label inside the card (Modern, Minimal).
- `card.windowControls`: draw the decorative minimize, maximize and close buttons.
- `motion`: `full`, `reduced` (no transitions, charts still move) or `none` (E-ink: no animations, charts redraw at most every 10 s).

### Tokens

Every theme must set all of these in `tokens.css`, inside `:root[data-theme="<id>"]`.

| Group | Tokens |
| --- | --- |
| Base colors | `--color-bg`, `--color-surface`, `--color-surface-alt`, `--color-border`, `--color-text`, `--color-text-muted` |
| Status colors | `--color-good`, `--color-warning`, `--color-critical` |
| Data accents | `--color-cpu`, `--color-gpu`, `--color-memory`, `--color-network`, `--color-media`, `--color-ai`, `--color-focus`, `--color-calendar` |
| Deck tiles | `--color-deck-1` … `--color-deck-6`, `--color-icon` |
| Type | `--font-display`, `--font-body`, `--font-data` |
| Shape | `--radius-card`, `--border-width`, `--shadow-card`, `--shadow-small`, `--shadow-pressed`, `--press-transform`, `--titlebar-height`, `--gap` |
| Charts | `--chart-line-width`, `--chart-fill-opacity`, `--chart-grid`, `--chart-glow` (blur around the line, `0` for none), and `--chart-stroke` on `.card` (line color; widgets set `--accent`) |
| Motion | `--motion-duration` |

Example (Retro):

```css
:root[data-theme="retro"] {
  --color-bg: #ecdcc6;
  --color-surface: #f6ecdc;
  --color-border: #2b2118;
  --color-text: #2b2118;
  --color-text-muted: #6e5a4a;
  --color-cpu: #2a9d8f;
  --font-display: "Archivo Black", sans-serif;
  --font-data: "Space Mono", monospace;
  --radius-card: 10px;
  --border-width: 2.5px;
  --shadow-card: 4px 4px 0 var(--color-border);
  --motion-duration: 180ms;
  /* … every other token … */
}
```

## Contributing a theme

1. Copy the `retro/` folder and rename it to your theme's id (lowercase, dashes only).
2. Edit `theme.json` and give every token a value in `tokens.css`.
3. Check all pages in the editor's live preview, in **landscape and portrait**.
4. Make sure text contrast is at least 4.5:1 against its background.
5. Import its `tokens.css` in `main.ts`, add its `theme.json` to `core/theme.ts` and its id to `THEMES` in the agent (`agent/core/src/domain/config.rs`).
6. Add a `preview.png` of the System page.
7. Open a pull request.

The panel's tests check that every token is set, that text is readable and that no widget uses a hard-coded color, so a theme can't break a widget and a widget can't break a theme.

Status: **Retro** (`retro/tokens.css`, the reference for every token) and **Modern** are in. For now the theme is changed in the agent's window: `theme modern`. The theme picker arrives with the visual editor in Phase 3, and the other three themes in Phase 5.
