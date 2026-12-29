import { createReading } from "../../core/reading";
import type { WidgetDefinition } from "../../core/registry";

/** The chart is at least this high, so a good connection doesn't look unstable. */
const GOOD = 50;

export const pingWidget: WidgetDefinition = {
  id: "ping",
  name: "Ping",
  title: () => "ping.exe",
  needs: ["stats.ping"],
  defaultSize: { w: 1, h: 1 },
  minSize: { w: 1, h: 1 },
  create(body, ctx) {
    const reading = createReading(body);
    const off = ctx.connection.on("stats.ping", (event) => {
      if (event.type !== "stats.ping") return;
      reading.push(event.ms ?? 0, GOOD);
      if (event.ms === null) reading.show("--", "", `No answer from ${event.server}`);
      else reading.show(event.ms < 1 ? "<1" : String(event.ms), "ms", `${event.server} · peak ${reading.peak()} ms`);
    });
    return {
      destroy() {
        off();
        reading.destroy();
      },
    };
  },
};
