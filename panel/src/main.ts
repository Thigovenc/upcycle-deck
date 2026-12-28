import "@fontsource/archivo-black/400.css";
import "@fontsource/space-mono/400.css";
import "@fontsource/space-mono/700.css";
import "@fontsource/inter/400.css";
import "@fontsource/inter/600.css";
import "./themes/base.css";
import "./themes/retro/tokens.css";

import { AgentApi } from "./core/api";
import { Connection } from "./core/connection";
import { renderPage } from "./core/render";
import { applyTheme } from "./core/theme";
import { toast } from "./core/toast";
import { registerBuiltInWidgets } from "./widgets";

registerBuiltInWidgets();

const app = document.getElementById("app")!;
const status = document.getElementById("status")!;
const api = new AgentApi();

function showFatal(message: string): void {
  app.innerHTML = `
    <div class="fatal">
      <h1>Can't reach your PC</h1>
      <p></p>
      <button type="button">Try again</button>
    </div>`;
  app.querySelector("p")!.textContent = message;
  app.querySelector("button")!.addEventListener("click", () => void boot());
}

async function boot(): Promise<void> {
  applyTheme("retro");
  let config;
  try {
    config = await api.config();
  } catch (err) {
    showFatal(err instanceof Error ? err.message : String(err));
    return;
  }
  applyTheme(config.theme);

  const connection = new Connection(api.streamUrl());
  let statusTimer: ReturnType<typeof setTimeout> | undefined;
  connection.onState((state) => {
    clearTimeout(statusTimer);
    if (state === "open") {
      status.hidden = true;
    } else {
      // Brief drops are normal; only say something if it lasts.
      statusTimer = setTimeout(() => {
        status.textContent = "Reconnecting to your PC…";
        status.hidden = false;
      }, 1500);
    }
  });
  connection.start();

  const actions = new Map(config.actions.map((a) => [a.id, a]));
  const page = config.layout.pages[0];
  if (!page) {
    showFatal("The layout has no pages.");
    return;
  }
  renderPage(app, page, config.layout.grid, (options) => ({ options, actions, api, connection, toast }));
}

void boot();
