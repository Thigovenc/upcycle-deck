import type { PanelConfig } from "./types";

/** Talks to the agent that served this page. */
export class AgentApi {
  constructor(private readonly base: string = "") {}

  async config(): Promise<PanelConfig> {
    const res = await fetch(`${this.base}/api/config`, { cache: "no-store" });
    if (!res.ok) throw new Error(`The agent answered ${res.status}`);
    return (await res.json()) as PanelConfig;
  }

  async runAction(id: string): Promise<void> {
    const res = await fetch(`${this.base}/api/actions/${encodeURIComponent(id)}/run`, { method: "POST" });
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
