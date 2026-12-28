# panel

The web panel, written in TypeScript. The same code runs in the editor's live preview (on the PC) and in the Android app's WebView.

```
core/               Grid, pages, connection and widget registry
widgets/<name>/     One widget per folder: index.ts, style.css and manifest.ts
themes/<name>/      One theme per folder: theme.json, tokens.css, chrome.css (see themes/README.md)
```

Each widget declares in its `manifest` its grid size, the options shown in the editor and the data topics it subscribes to (`needs`).

🚧 No code yet: work starts in Phase 1.
