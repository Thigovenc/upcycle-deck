import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { getWidget, listWidgets } from "../../../panel/src/core/registry";
import { type Config, freeSpot, type Page, problem, type WidgetPlacement } from "./config";
import { Inspector } from "./Inspector";
import { Phone } from "./Phone";
import { type Device, Phones } from "./Phones";
import { pageFrom, TEMPLATES } from "./templates";

const TOLD_KEY = "upcycle.told-about-tray";

type Notice = { text: string; error?: boolean } | null;

export function Editor() {
  const [config, setConfig] = useState<Config | null>(null);
  const [saved, setSaved] = useState("");
  const [themes, setThemes] = useState<string[]>([]);
  const [pageIndex, setPageIndex] = useState(0);
  const [selected, setSelected] = useState<number | null>(null);
  const [portrait, setPortrait] = useState(false);
  const [phones, setPhones] = useState(false);
  const [choosing, setChoosing] = useState(false);
  const [notice, setNotice] = useState<Notice>(null);

  const dirty = config !== null && JSON.stringify(config) !== saved;
  const dirtyRef = useRef(dirty);
  dirtyRef.current = dirty;
  useEffect(() => void invoke("mark_unsaved", { value: dirty }), [dirty]);

  const load = useCallback(async () => {
    try {
      const loaded = await invoke<Config>("load_config");
      if (dirtyRef.current) return;
      setSaved(JSON.stringify(loaded));
      setConfig(loaded);
      setPageIndex((i) => Math.min(i, loaded.layout.pages.length - 1));
      setNotice(null);
    } catch (err) {
      setNotice({ text: String(err), error: true });
    }
  }, []);

  useEffect(() => {
    void load();
    void invoke<string[]>("themes").then(setThemes);
    // Nothing to see without a phone, so start there.
    void invoke<Device[]>("devices").then((list) => list.length === 0 && setPhones(true));
    // The file or the theme may have changed outside while the window was behind.
    const onFocus = () => void (dirtyRef.current || load());
    window.addEventListener("focus", onFocus);
    const events = [
      listen("pair", () => setPhones(true)),
      listen("closing", () => {
        if (!localStorage.getItem(TOLD_KEY)) {
          window.alert("Upcycle Deck keeps running next to the clock, so your phone stays connected. To stop it, right-click its icon there and choose Quit.");
          localStorage.setItem(TOLD_KEY, "yes");
        }
        void invoke("hide_window");
      }),
      listen("quitting", () => {
        if (!dirtyRef.current || window.confirm("Quit without saving your changes?")) void invoke("quit");
      }),
    ];
    return () => {
      window.removeEventListener("focus", onFocus);
      for (const event of events) void event.then((stop) => stop());
    };
  }, [load]);

  const save = useCallback(async () => {
    if (!config) return;
    const wrong = problem(config);
    if (wrong) {
      setNotice({ text: wrong, error: true });
      return;
    }
    try {
      await invoke("save_config", { config });
      setSaved(JSON.stringify(config));
      setNotice({ text: "Saved. Every open panel now shows it." });
    } catch (err) {
      setNotice({ text: String(err), error: true });
    }
  }, [config]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.ctrlKey && event.key === "s") {
        event.preventDefault();
        if (dirtyRef.current) void save();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [save]);

  if (!config) return <p className="loading">{notice?.text ?? "Loading…"}</p>;

  const { grid, pages } = config.layout;
  const page = pages[pageIndex];

  const change = (next: Config) => {
    setNotice(null);
    setConfig(next);
  };
  const setPages = (next: Page[]) => change({ ...config, layout: { ...config.layout, pages: next } });
  const setPage = (next: Page) => setPages(pages.map((p, i) => (i === pageIndex ? next : p)));
  const setWidget = (index: number, next: WidgetPlacement) =>
    setPage({ ...page, widgets: page.widgets.map((w, i) => (i === index ? next : w)) });
  const removeWidget = (index: number) => {
    setSelected(null);
    setPage({ ...page, widgets: page.widgets.filter((_, i) => i !== index) });
  };
  const open = (index: number) => {
    setPageIndex(index);
    setSelected(null);
    setChoosing(false);
  };

  const addWidget = (id: string) => {
    const def = getWidget(id)!;
    const spot = freeSpot(page, grid, def.defaultSize, def.minSize);
    if (!spot) {
      setNotice({ text: "This page is full. Shrink or remove a widget, or add a page.", error: true });
      return;
    }
    setPage({ ...page, widgets: [...page.widgets, { widget: id, ...spot, options: {} }] });
    setSelected(page.widgets.length);
    setPortrait(false);
  };
  const addPage = (next: Page) => {
    setPages([...pages, next]);
    open(pages.length);
  };
  const removePage = () => {
    if (page.widgets.length > 0 && !window.confirm(`Delete the page "${page.name}" and its widgets?`)) return;
    setPages(pages.filter((_, i) => i !== pageIndex));
    open(Math.max(0, pageIndex - 1));
  };
  const movePage = (by: number) => {
    const next = [...pages];
    [next[pageIndex], next[pageIndex + by]] = [next[pageIndex + by], next[pageIndex]];
    setPages(next);
    open(pageIndex + by);
  };

  return (
    <div className="editor">
      {phones && <Phones onClose={() => setPhones(false)} />}
      <header className="top">
        <h1>Upcycle Deck</h1>
        <label className="top__theme">
          Theme
          <select value={config.theme} onChange={(e) => change({ ...config, theme: e.target.value })}>
            {themes.map((id) => (
              <option key={id} value={id}>
                {id[0].toUpperCase() + id.slice(1)}
              </option>
            ))}
          </select>
        </label>
        <button onClick={() => setPhones(true)}>Phones</button>
        <p className={notice?.error ? "notice notice--error" : "notice"} role="status">
          {notice?.text ?? (dirty ? "You have changes to save." : "")}
        </p>
        <button className="primary" disabled={!dirty} onClick={() => void save()}>
          Save
        </button>
      </header>

      <aside className="side">
        <h2>Pages</h2>
        <ol className="pages-list">
          {pages.map((p, i) => (
            <li key={i}>
              <button aria-current={i === pageIndex ? "page" : undefined} onClick={() => open(i)}>
                {p.name || "No name"}
              </button>
            </li>
          ))}
        </ol>
        <button aria-expanded={choosing} onClick={() => setChoosing(!choosing)}>
          Add page
        </button>
        {choosing && (
          <div className="templates">
            <button onClick={() => addPage({ name: `Page ${pages.length + 1}`, widgets: [] })}>
              Empty
              <small>Choose every widget</small>
            </button>
            {TEMPLATES.map((template) => (
              <button key={template.name} onClick={() => addPage(pageFrom(template, grid, pages))}>
                {template.name}
                <small>{template.about}</small>
              </button>
            ))}
          </div>
        )}

        <h2>Add a widget</h2>
        <div className="palette">
          {listWidgets().map((def) => (
            <button key={def.id} onClick={() => addWidget(def.id)}>
              {def.name}
            </button>
          ))}
        </div>
      </aside>

      <main className="stage">
        <div className="stage__bar">
          <label>
            Page name
            <input value={page.name} onChange={(e) => setPage({ ...page, name: e.target.value })} />
          </label>
          <button disabled={pageIndex === 0} onClick={() => movePage(-1)}>
            Move earlier
          </button>
          <button disabled={pageIndex === pages.length - 1} onClick={() => movePage(1)}>
            Move later
          </button>
          <button disabled={pages.length === 1} onClick={removePage}>
            Delete page
          </button>
          <button className="stage__turn" aria-pressed={portrait} onClick={() => setPortrait(!portrait)}>
            {portrait ? "Back to landscape" : "See in portrait"}
          </button>
        </div>
        <Phone
          config={config}
          page={page}
          portrait={portrait}
          selected={selected}
          onSelect={setSelected}
          onPlace={(index, rect) => setWidget(index, { ...page.widgets[index], ...rect })}
          onRemove={removeWidget}
        />
        <p className="hint">
          {portrait
            ? "In portrait the phone stacks the widgets by itself. Go back to landscape to move them."
            : "Drag a widget to move it and its corner to resize it. With the keyboard: arrows move, Shift + arrows resize, Delete removes."}
        </p>
      </main>

      <Inspector
        config={config}
        widget={selected === null ? undefined : page.widgets[selected]}
        onConfig={change}
        onWidget={(next, base) => {
          const from = base ?? config;
          const nextPage = { ...page, widgets: page.widgets.map((w, i) => (i === selected ? next : w)) };
          change({ ...from, layout: { ...from.layout, pages: pages.map((p, i) => (i === pageIndex ? nextPage : p)) } });
        }}
        onRemove={() => selected !== null && removeWidget(selected)}
      />
    </div>
  );
}
