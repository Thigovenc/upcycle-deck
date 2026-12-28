import { createReading } from "../../core/reading";
import type { WidgetDefinition } from "../../core/registry";
import { size } from "../../core/units";

/** The chart is at least this high, so a quiet network doesn't look busy. */
const QUIET = 100 * 1024;

export const networkWidget: WidgetDefinition = {
  id: "network",
  name: "Network",
  title: () => "network.sys",
  needs: ["stats.network"],
  defaultSize: { w: 2, h: 1 },
  minSize: { w: 1, h: 1 },
  create(body, ctx) {
    const reading = createReading(body);
    const speed = (bytes: number) => `${size(bytes).join(" ")}/s`;
    const off = ctx.connection.on("stats.network", (event) => {
      if (event.type !== "stats.network") return;
      reading.push(event.down, QUIET);
      const [value, unit] = size(event.down);
      reading.show(value, `${unit}/s`, `Download · peak ${speed(reading.peak())}`, `↑ ${speed(event.up)}`);
    });
    return {
      destroy() {
        off();
        reading.destroy();
      },
    };
  },
};
