import { createReading } from "../../core/reading";
import type { WidgetDefinition } from "../../core/registry";
import { size } from "../../core/units";

export const memoryWidget: WidgetDefinition = {
  id: "memory",
  name: "Memory",
  title: () => "memory.sys",
  needs: ["stats.memory"],
  defaultSize: { w: 2, h: 1 },
  minSize: { w: 1, h: 1 },
  create(body, ctx) {
    const reading = createReading(body);
    const off = ctx.connection.on("stats.memory", (event) => {
      if (event.type !== "stats.memory") return;
      const percent = event.total > 0 ? (event.used / event.total) * 100 : 0;
      reading.show(percent.toFixed(0), "%", `${size(event.used).join(" ")} of ${size(event.total).join(" ")}`);
      reading.push(percent, 100);
    });
    return {
      destroy() {
        off();
        reading.destroy();
      },
    };
  },
};
