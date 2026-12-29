import { createReading } from "../../core/reading";
import type { WidgetDefinition } from "../../core/registry";
import { degrees, size } from "../../core/units";

export const gpuWidget: WidgetDefinition = {
  id: "gpu",
  name: "Graphics card",
  title: () => "gpu.sys",
  needs: ["stats.gpu"],
  defaultSize: { w: 2, h: 1 },
  minSize: { w: 1, h: 1 },
  create(body, ctx) {
    const reading = createReading(body);
    const off = ctx.connection.on("stats.gpu", (event) => {
      if (event.type !== "stats.gpu") return;
      if (!event.gpu) {
        reading.show("--", "", "No graphics card to read");
        return;
      }
      const { name, usage, memory_used, memory_total, temperature } = event.gpu;
      const memory = `${size(memory_used).join(" ")} of ${size(memory_total).join(" ")}`;
      reading.show(usage.toFixed(0), "%", `${memory} · ${name}`, degrees(temperature));
      reading.push(usage, 100);
    });
    return {
      destroy() {
        off();
        reading.destroy();
      },
    };
  },
};
