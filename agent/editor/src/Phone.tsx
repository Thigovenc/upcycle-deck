import { type KeyboardEvent, type PointerEvent, useEffect, useLayoutEffect, useRef, useState } from "react";
import { getWidget } from "../../../panel/src/core/registry";
import { type Config, fits, type Page, publicView, type Rect } from "./config";
import type { PreviewRequest } from "./preview";

// The size, in CSS pixels, of a common phone held sideways.
const LONG = 780;
const SHORT = 360;

interface Props {
  config: Config;
  page: Page;
  portrait: boolean;
  selected: number | null;
  onSelect: (index: number | null) => void;
  onPlace: (index: number, rect: Rect) => void;
  onRemove: (index: number) => void;
}

interface Drag {
  index: number;
  resize: boolean;
  startX: number;
  startY: number;
  from: Rect;
  to: Rect;
}

/** The real panel in a frame, with a layer on top that catches the mouse and the keyboard. */
export function Phone({ config, page, portrait, selected, onSelect, onPlace, onRemove }: Props) {
  const { grid } = config.layout;
  const frame = useRef<HTMLIFrameElement>(null);
  const space = useRef<HTMLDivElement>(null);
  const [ready, setReady] = useState(false);
  const [gap, setGap] = useState(14);
  const [scale, setScale] = useState(1);
  const [drag, showDrag] = useState<Drag | null>(null);
  // Mouse events can arrive faster than React draws, so they read the drag from here.
  const dragging = useRef<Drag | null>(null);
  const setDrag = (next: Drag | null) => {
    dragging.current = next;
    showDrag(next);
  };

  const width = portrait ? SHORT : LONG;
  const height = portrait ? LONG : SHORT;

  useEffect(() => {
    const onMessage = (message: MessageEvent<{ ready?: true; gap?: number }>) => {
      if (message.source !== frame.current?.contentWindow) return;
      if (message.data.ready) setReady(true);
      if (message.data.gap) setGap(message.data.gap);
    };
    window.addEventListener("message", onMessage);
    return () => window.removeEventListener("message", onMessage);
  }, []);

  useEffect(() => {
    if (!ready) return;
    const { theme, pomodoro, wellness, processes } = config;
    const actions = config.actions.map(publicView);
    const request: PreviewRequest = { theme, grid, page, actions, pomodoro, wellness, processes };
    frame.current?.contentWindow?.postMessage(request, window.location.origin);
  }, [ready, config, grid, page]);

  useLayoutEffect(() => {
    const el = space.current!;
    const measure = () => setScale(Math.min((el.clientWidth - 40) / width, (el.clientHeight - 40) / height, 1.4));
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    measure();
    return () => observer.disconnect();
  }, [width, height]);

  const smallest = (index: number) => getWidget(page.widgets[index].widget)?.minSize ?? { w: 1, h: 1 };

  const start = (event: PointerEvent, index: number, resize: boolean) => {
    if (event.button !== 0) return;
    event.stopPropagation();
    event.currentTarget.setPointerCapture(event.pointerId);
    const { x, y, w, h } = page.widgets[index];
    const from = { x, y, w, h };
    onSelect(index);
    setDrag({ index, resize, startX: event.clientX, startY: event.clientY, from, to: from });
  };

  const move = (event: PointerEvent) => {
    const drag = dragging.current;
    if (!drag) return;
    const cellWidth = ((LONG - gap) / grid.columns) * scale;
    const cellHeight = ((SHORT - gap) / grid.rows) * scale;
    const dx = Math.round((event.clientX - drag.startX) / cellWidth);
    const dy = Math.round((event.clientY - drag.startY) / cellHeight);
    const { from } = drag;
    const min = smallest(drag.index);
    const to = drag.resize
      ? { ...from, w: clamp(from.w + dx, min.w, grid.columns - from.x), h: clamp(from.h + dy, min.h, grid.rows - from.y) }
      : { ...from, x: clamp(from.x + dx, 0, grid.columns - from.w), y: clamp(from.y + dy, 0, grid.rows - from.h) };
    setDrag({ ...drag, to });
  };

  const drop = () => {
    const drag = dragging.current;
    if (drag && !same(drag.from, drag.to) && fits(page, grid, drag.to, drag.index)) onPlace(drag.index, drag.to);
    setDrag(null);
  };

  const onKey = (event: KeyboardEvent, index: number) => {
    if (event.key === "Delete") {
      onRemove(index);
      return;
    }
    const step = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[event.key];
    if (!step) return;
    event.preventDefault();
    const { x, y, w, h } = page.widgets[index];
    const min = smallest(index);
    const rect = event.shiftKey ? { x, y, w: w + step[0], h: h + step[1] } : { x: x + step[0], y: y + step[1], w, h };
    if (rect.w >= min.w && rect.h >= min.h && fits(page, grid, rect, index)) onPlace(index, rect);
  };

  return (
    <div className="space" ref={space} onPointerDown={() => onSelect(null)}>
      <div className="phone" style={{ width: width * scale, height: height * scale }}>
        <div className="phone__screen" style={{ width, height, transform: `scale(${scale})` }}>
          <iframe ref={frame} src="preview.html" title="What the phone shows" tabIndex={-1} />
          {!portrait && (
            <div
              className="layer"
              style={{
                padding: gap,
                gap,
                gridTemplateColumns: `repeat(${grid.columns}, minmax(0, 1fr))`,
                gridTemplateRows: `repeat(${grid.rows}, minmax(0, 1fr))`,
              }}
            >
              {Array.from({ length: grid.columns * grid.rows }, (_, i) => ({ x: i % grid.columns, y: Math.floor(i / grid.columns), w: 1, h: 1 }))
                .filter((cell) => fits(page, grid, cell))
                .map((cell) => (
                  <div key={`cell-${cell.x}-${cell.y}`} className="cell" style={area(cell)} />
                ))}
              {page.widgets.map((w, i) => (
                <div
                  key={i}
                  className="block"
                  role="button"
                  tabIndex={0}
                  aria-label={`${getWidget(w.widget)?.name ?? w.widget}, column ${w.x + 1}, row ${w.y + 1}`}
                  aria-pressed={selected === i}
                  style={area(w)}
                  onFocus={() => onSelect(i)}
                  onKeyDown={(e) => onKey(e, i)}
                  onPointerDown={(e) => start(e, i, false)}
                  onPointerMove={move}
                  onPointerUp={drop}
                  onPointerCancel={() => setDrag(null)}
                  onLostPointerCapture={() => setDrag(null)}
                >
                  <span className="block__corner" onPointerDown={(e) => start(e, i, true)} onPointerMove={move} />
                </div>
              ))}
              {drag && !same(drag.from, drag.to) && (
                <div
                  className={fits(page, grid, drag.to, drag.index) ? "ghost" : "ghost ghost--blocked"}
                  style={area(drag.to)}
                />
              )}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

function area({ x, y, w, h }: Rect) {
  return { gridColumn: `${x + 1} / span ${w}`, gridRow: `${y + 1} / span ${h}` };
}

function same(a: Rect, b: Rect): boolean {
  return a.x === b.x && a.y === b.y && a.w === b.w && a.h === b.h;
}

function clamp(value: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, value));
}
