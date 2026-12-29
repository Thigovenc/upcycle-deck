import { createReading } from "../../core/reading";
import type { WidgetDefinition } from "../../core/registry";
import { degrees } from "../../core/units";

export const cpuWidget: WidgetDefinition = {
  id: "cpu",
  name: "Processor",
  title: () => "cpu.sys",
  needs: ["stats.cpu"],
  defaultSize: { w: 2, h: 2 },
  minSize: { w: 1, h: 1 },
  create(body, ctx) {
    const reading = createReading(body);
    const off = ctx.connection.on("stats.cpu", (event) => {
      if (event.type !== "stats.cpu") return;
      const cores = event.cores.length;
      reading.show(event.usage.toFixed(0), "%", event.name, degrees(event.temperature) ?? (cores > 0 ? `${cores} cores` : undefined));
      reading.push(event.usage, 100);
    });
    return {
      destroy() {
        off();
        reading.destroy();
      },
    };
  },
};
