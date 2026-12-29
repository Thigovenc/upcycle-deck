import "./style.css";
import { deckSlot, iconSvg } from "../../core/icons";
import type { WidgetDefinition } from "../../core/registry";

export const buttonWidget: WidgetDefinition = {
  id: "button",
  name: "Button",
  needs: [],
  defaultSize: { w: 1, h: 1 },
  minSize: { w: 1, h: 1 },
  create(body, ctx) {
    const actionId = typeof ctx.options.action === "string" ? ctx.options.action : "";
    const action = ctx.actions.get(actionId);

    const button = document.createElement("button");
    button.type = "button";
    button.className = "deck-button";
    const icon = document.createElement("span");
    icon.className = "deck-button__icon";
    icon.style.setProperty("--tile", `var(--color-deck-${deckSlot(action?.icon)})`);
    icon.innerHTML = iconSvg(action?.icon);
    const label = document.createElement("span");
    label.className = "deck-button__label";
    label.textContent = action?.label ?? "Not set";
    button.append(icon, label);
    body.append(button);

    if (!action) {
      button.disabled = true;
      return {};
    }

    let busy = false;
    const onClick = async () => {
      if (busy) return;
      busy = true;
      button.classList.add("is-busy");
      try {
        await ctx.api.runAction(action.id);
        if (action.kind === "url") ctx.toast(`Opening ${action.label} in your browser…`);
        else if (action.kind === "keys") ctx.toast(`Pressed ${action.label} on your PC`);
        else ctx.toast(`Opening ${action.label} on your PC…`);
      } catch (err) {
        ctx.toast(err instanceof Error ? err.message : "Could not run the action", "error");
      } finally {
        busy = false;
        button.classList.remove("is-busy");
      }
    };
    button.addEventListener("click", onClick);
    return { destroy: () => button.removeEventListener("click", onClick) };
  },
};
