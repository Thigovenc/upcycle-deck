import { drawAreaChart } from "./chart";
import { History } from "./history";

const CAPACITY = 120; // two minutes at one reading per second

/** A large number with a chart of the last two minutes, as the system widgets show it. */
export interface Reading {
  /** `extra` goes in a small tag on the right. */
  show(value: string, unit: string, detail: string, extra?: string): void;
  /** Adds a value to the chart. Its top is `top`, or the highest value on it when that is larger. */
  push(value: number, top: number): void;
  /** The highest value on the chart. */
  peak(): number;
  destroy(): void;
}

export function createReading(body: HTMLElement): Reading {
  body.innerHTML = `
    <div class="reading">
      <div class="reading__top">
        <span class="reading__value" data-value>--</span><span class="reading__unit" data-unit></span>
        <span class="tag reading__extra" data-extra hidden></span>
      </div>
      <div class="reading__detail" data-detail>Waiting for the PC…</div>
      <canvas class="chart reading__chart" aria-hidden="true"></canvas>
    </div>`;
  const find = (name: string) => body.querySelector<HTMLElement>(`[data-${name}]`)!;
  const [value, unit, extra, detail] = ["value", "unit", "extra", "detail"].map(find);
  const canvas = body.querySelector("canvas")!;
  const history = new History(CAPACITY);
  let scale = 100;

  const peak = () => Math.max(0, ...history.toArray());
  const redraw = () => {
    const top = Math.max(scale, peak());
    drawAreaChart(canvas, history.toArray().map((v) => (v / top) * 100), CAPACITY);
  };
  const resize = new ResizeObserver(redraw);
  resize.observe(canvas);

  return {
    show(newValue, newUnit, newDetail, newExtra) {
      value.textContent = newValue;
      unit.textContent = newUnit;
      detail.textContent = newDetail;
      extra.hidden = !newExtra;
      extra.textContent = newExtra ?? "";
    },
    push(newValue, top) {
      history.push(newValue);
      scale = top;
      redraw();
    },
    peak,
    destroy: () => resize.disconnect(),
  };
}
