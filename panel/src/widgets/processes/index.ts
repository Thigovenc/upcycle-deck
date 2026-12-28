import "./style.css";
import type { WidgetDefinition } from "../../core/registry";
import { size } from "../../core/units";

const SHOWN = 5;

/** The programs that use the most of the PC. Where the PC allows it, tapping one offers to end it. */
export const processesWidget: WidgetDefinition = {
  id: "processes",
  name: "Processes",
  title: () => "top.exe",
  needs: ["stats.processes"],
  defaultSize: { w: 2, h: 2 },
  minSize: { w: 2, h: 2 },
  create(body, ctx) {
    // The rows stay and only their text changes: replacing one under a finger would lose the tap.
    const row = `
      <button type="button" class="processes__row" disabled>
        <span class="processes__name"></span><span></span><span></span>
        <span class="processes__end" aria-hidden="true"></span>
      </button>`;
    body.innerHTML = `
      <div class="processes">
        <div class="processes__head"><span data-title>Waiting for the PC…</span><span>CPU</span><span>Memory</span><span></span></div>
        ${row.repeat(SHOWN)}
      </div>
      <div class="processes__ask" role="alertdialog" hidden>
        <p class="processes__question"></p>
        <p>Anything not saved in it will be lost.</p>
        <div class="processes__answers">
          <button type="button" class="push" data-cancel>Cancel</button>
          <button type="button" class="push push--main" data-end>End it</button>
        </div>
      </div>`;
    const list = body.querySelector<HTMLElement>(".processes")!;
    const title = body.querySelector<HTMLElement>("[data-title]")!;
    const rows = [...body.querySelectorAll<HTMLButtonElement>(".processes__row")];
    const ask = body.querySelector<HTMLElement>(".processes__ask")!;
    const question = body.querySelector<HTMLElement>(".processes__question")!;
    const end = body.querySelector<HTMLButtonElement>("[data-end]")!;
    let chosen = "";

    const off = ctx.connection.on("stats.processes", (event) => {
      if (event.type !== "stats.processes") return;
      title.textContent = "Using the most";
      rows.forEach((row, i) => {
        const program = event.programs[i];
        const [name, usage, memory, cross] = row.children;
        name.textContent = program?.name ?? "";
        usage.textContent = program ? `${program.usage.toFixed(program.usage < 10 ? 1 : 0)}%` : "";
        memory.textContent = program ? size(program.memory).join(" ") : "";
        cross.textContent = program?.can_end ? "×" : "";
        row.disabled = !program?.can_end;
      });
    });

    const show = (asking: boolean) => {
      ask.hidden = !asking;
      list.hidden = asking;
      end.disabled = false;
    };
    for (const row of rows) {
      row.addEventListener("click", () => {
        chosen = row.children[0].textContent!;
        question.textContent = `End ${chosen}?`;
        show(true);
      });
    }
    body.querySelector("[data-cancel]")!.addEventListener("click", () => show(false));
    end.addEventListener("click", async () => {
      end.disabled = true;
      try {
        await ctx.api.endProgram(chosen);
        ctx.toast(`${chosen} was ended`);
      } catch (err) {
        ctx.toast(err instanceof Error ? err.message : "Could not end it", "error");
      }
      show(false);
    });
    return { destroy: off };
  },
};
