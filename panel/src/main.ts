import "@fontsource/archivo-black/400.css";
import "@fontsource/space-mono/400.css";
import "@fontsource/space-mono/700.css";
import "@fontsource/inter/400.css";
import "@fontsource/inter/600.css";
import "./themes/base.css";
import "./themes/retro/tokens.css";
import "./themes/modern/tokens.css";

import { AgentApi, NotPairedError } from "./core/api";
import { Connection } from "./core/connection";
import { reportLostConnection } from "./core/host";
import { renderPages } from "./core/pages";
import { applyTheme, startWithLastTheme } from "./core/theme";
import { toast } from "./core/toast";
import { registerBuiltInWidgets } from "./widgets";

registerBuiltInWidgets();

const app = document.getElementById("app")!;
const status = document.getElementById("status")!;
const api = new AgentApi();

function showFatal(error: unknown): void {
  status.hidden = true;
  app.innerHTML = `
    <div class="fatal">
      <h1></h1>
      <p></p>
      <button type="button">Try again</button>
    </div>`;
  const paired = !(error instanceof NotPairedError);
  app.querySelector("h1")!.textContent = paired ? "Can't reach your PC" : "This device isn't paired";
  app.querySelector("p")!.textContent = error instanceof Error ? error.message : String(error);
  app.querySelector("button")!.addEventListener("click", () => void boot());
}

async function boot(): Promise<void> {
  startWithLastTheme();
  let config;
  try {
    config = await api.config();
  } catch (err) {
    showFatal(err);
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
    if (state === "closed") void stopIfForgotten();
  });
  // A refused WebSocket looks like a network problem, so ask the API which one it is.
  const stopIfForgotten = async () => {
    const err = await api.config().then(() => null, (e: unknown) => e);
    if (!(err instanceof NotPairedError)) return;
    connection.stop();
    clearTimeout(statusTimer);
    showFatal(err);
  };
  connection.on("theme", (event) => {
    if (event.type === "theme") applyTheme(event.id);
  });
  reportLostConnection(connection, window.UpcycleApp);
  connection.start();

  const actions = new Map(config.actions.map((a) => [a.id, a]));
  renderPages(app, config.layout, (options) => ({ options, actions, api, connection, toast }));
}

void boot();
