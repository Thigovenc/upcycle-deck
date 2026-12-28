import "./style.css";
import { drawAreaChart } from "../../core/chart";
import { History } from "../../core/history";
import type { WidgetDefinition } from "../../core/registry";
import type { CpuStats } from "../../core/types";

const CAPACITY = 120; // two minutes at one reading per second

export const cpuWidget: WidgetDefinition = {
  id: "cpu",
  name: "Processor",
  title: () => "cpu.sys",
  needs: ["stats.cpu"],
  defaultSize: { w: 2, h: 2 },
  minSize: { w: 1, h: 1 },
  create(body, ctx) {
    body.innerHTML = `
      <div class="cpu">
        <div class="cpu__top">
          <span class="cpu__value" data-value>--</span><span class="cpu__unit">%</span>
          <span class="tag cpu__cores" data-cores hidden></span>
        </div>
        <div class="cpu__name" data-name>Waiting for the PC…</div>
        <canvas class="chart cpu__chart" aria-hidden="true"></canvas>
      </div>`;
    const value = body.querySelector<HTMLElement>("[data-value]")!;
    const name = body.querySelector<HTMLElement>("[data-name]")!;
    const cores = body.querySelector<HTMLElement>("[data-cores]")!;
    const canvas = body.querySelector<HTMLCanvasElement>("canvas")!;
    const history = new History(CAPACITY);

    const redraw = () => drawAreaChart(canvas, history.toArray(), CAPACITY);
    const resize = new ResizeObserver(redraw);
    resize.observe(canvas);

    const off = ctx.connection.on("stats.cpu", (event) => {
      const stats = event as CpuStats;
      history.push(stats.usage);
      value.textContent = stats.usage.toFixed(0);
      name.textContent = stats.name;
      if (stats.cores.length > 0) {
        cores.hidden = false;
        cores.textContent = `${stats.cores.length} cores`;
      }
      redraw();
    });

    return {
      destroy() {
        off();
        resize.disconnect();
      },
    };
  },
};
