import "./style.css";
import { CHECK } from "../../core/icons";
import type { WidgetDefinition } from "../../core/registry";
import type { Task } from "../../core/types";

/** The to-do list. It is written on the PC; here tasks are marked as done. */
export const tasksWidget: WidgetDefinition = {
  id: "tasks",
  name: "Tasks",
  title: () => "todo.txt",
  needs: ["tasks"],
  defaultSize: { w: 2, h: 2 },
  minSize: { w: 1, h: 1 },
  create(body, ctx) {
    body.innerHTML = `
      <div class="tasks">
        <div class="tasks__top" data-top>Waiting for the PC…</div>
        <div class="tasks__list" data-list></div>
      </div>`;
    const top = body.querySelector<HTMLElement>("[data-top]")!;
    const list = body.querySelector<HTMLElement>("[data-list]")!;

    const row = (task: Task) => {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "tasks__task";
      button.setAttribute("aria-pressed", String(task.done));
      button.innerHTML = `<span class="check" aria-hidden="true">${CHECK}</span><span class="tasks__text"></span>`;
      button.querySelector(".tasks__text")!.textContent = task.text;
      button.addEventListener("click", () => {
        ctx.api.markTask(task.id, !task.done).catch((err: unknown) => {
          ctx.toast(err instanceof Error ? err.message : "Could not mark the task", "error");
        });
      });
      return button;
    };

    const off = ctx.connection.on("tasks", (event) => {
      if (event.type !== "tasks") return;
      const open = event.tasks.filter((t) => !t.done);
      const done = event.tasks.filter((t) => t.done);
      if (event.tasks.length === 0) top.textContent = "No tasks. Write them on the PC.";
      else top.textContent = open.length === 0 ? "All done!" : `${open.length} to do`;
      list.replaceChildren(...[...open, ...done].map(row));
    });
    return { destroy: off };
  },
};
