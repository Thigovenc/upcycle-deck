# panel

The web panel, written in TypeScript with Vite. The same code runs in the Android app's WebView and, from Phase 3, in the editor's live preview.

```
src/
  core/               Connection (WebSocket), API client, widget registry, grid renderer, pages, charts, icons
  widgets/<name>/     One widget per folder: index.ts (definition) and style.css
  themes/
    base.css          Layout and card frame, built only from tokens
    <theme>/          One theme per folder: theme.json and tokens.css (see themes/README.md)
  main.ts
tests/                Tests, in the same folders as src/
```

Each widget declares its grid size, its title and the stream topics it listens to (`needs`). Widgets only use theme tokens, never fixed colors.

## Develop

```bash
pnpm install
pnpm dev     # http://localhost:5173/panel/, proxies /api and /pair to an agent on 127.0.0.1:8765
pnpm test
pnpm build   # dist/, served by the agent at /panel/
```

The agent only answers paired browsers. Open `http://localhost:5173/pair` once and type the code shown under **Phones** in the agent's window.
