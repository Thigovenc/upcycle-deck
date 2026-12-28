import type { Connection } from "./connection";

/** What the Android app offers the panel. Missing in a normal browser. */
export interface HostApp {
  connectionLost(): void;
}

declare global {
  interface Window {
    UpcycleApp?: HostApp;
  }
}

const LOST_AFTER_MS = 8000;

/** Tells the app when the PC stays away: only the app can look for its new address. */
export function reportLostConnection(connection: Pick<Connection, "onState">, app: HostApp | undefined): void {
  if (!app) return;
  let timer: ReturnType<typeof setTimeout> | undefined;
  connection.onState((state) => {
    if (state === "open") {
      clearTimeout(timer);
      timer = undefined;
    } else {
      timer ??= setTimeout(() => app.connectionLost(), LOST_AFTER_MS);
    }
  });
}
