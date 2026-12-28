import type { PanelConfig } from "./types";

/** The agent does not know this device, or no longer does. */
export class NotPairedError extends Error {
  constructor() {
    super("On the PC, press Enter in the agent's window and pair this device with the new code.");
  }
}

/** Talks to the agent that served this page. */
export class AgentApi {
  constructor(private readonly base: string = "") {}

  async config(): Promise<PanelConfig> {
    const res = await fetch(`${this.base}/api/config`, { cache: "no-store" });
    if (res.status === 401) throw new NotPairedError();
    if (!res.ok) throw new Error(`The agent answered ${res.status}`);
    return (await res.json()) as PanelConfig;
  }

  async runAction(id: string): Promise<void> {
    const res = await fetch(`${this.base}/api/actions/${encodeURIComponent(id)}/run`, { method: "POST" });
    if (res.status === 401) throw new NotPairedError();
    if (!res.ok) {
      const body = (await res.json().catch(() => ({}))) as { error?: string };
      throw new Error(body.error ?? `The agent answered ${res.status}`);
    }
  }

  streamUrl(): string {
    const origin = this.base || window.location.origin;
    return `${origin.replace(/^http/, "ws")}/api/stream`;
  }
}
