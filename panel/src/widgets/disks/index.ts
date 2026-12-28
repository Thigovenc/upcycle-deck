import "./style.css";
import type { WidgetDefinition } from "../../core/registry";
import { size } from "../../core/units";

/** From here on the bar calls for attention. */
const ALMOST_FULL = 0.9;

export const disksWidget: WidgetDefinition = {
  id: "disks",
  name: "Disks",
  title: () => "disks.sys",
  needs: ["stats.disks"],
  defaultSize: { w: 2, h: 1 },
  minSize: { w: 1, h: 1 },
  create(body, ctx) {
    body.innerHTML = `<ul class="disks"><li>Waiting for the PC…</li></ul>`;
    const list = body.querySelector("ul")!;
    const off = ctx.connection.on("stats.disks", (event) => {
      if (event.type !== "stats.disks") return;
      const rows = event.disks.map((disk) => {
        const used = disk.used / disk.total;
        const row = document.createElement("li");
        row.className = "disks__disk";
        row.classList.toggle("is-full", used >= ALMOST_FULL);
        row.innerHTML = `
          <span class="disks__name"></span><span>${size(disk.total - disk.used).join(" ")} free</span>
          <div class="meter" aria-hidden="true"><div class="meter__fill" style="transform: scaleX(${used})"></div></div>`;
        row.querySelector(".disks__name")!.textContent = disk.name;
        return row;
      });
      list.replaceChildren(...rows);
    });
    return { destroy: off };
  },
};
