import type { DayPeriod, PanelConfig } from "./types";

/** The agent does not know this device, or no longer does. */
export class NotPairedError extends Error {
  constructor() {
    super("On the PC, open Upcycle Deck, click Phones and pair this device with the new code.");
  }
}

export type MediaCommand = "toggle" | "next" | "previous";

export type PomodoroCommand = "start" | "pause" | "skip" | "reset";

/** Talks to the agent that served this page. */
export class AgentApi {
  constructor(private readonly base: string = "") {}

  async config(): Promise<PanelConfig> {
    const res = await fetch(`${this.base}/api/config`, { cache: "no-store" });
    if (res.status === 401) throw new NotPairedError();
    if (!res.ok) throw new Error(`The agent answered ${res.status}`);
    return (await res.json()) as PanelConfig;
  }

  runAction(id: string): Promise<void> {
    return this.send("POST", `/api/actions/${encodeURIComponent(id)}/run`);
  }

  pomodoro(command: PomodoroCommand): Promise<void> {
    return this.send("POST", `/api/pomodoro/${command}`);
  }

  markWater(period: DayPeriod, taken: boolean): Promise<void> {
    return this.send(taken ? "PUT" : "DELETE", `/api/water/${period}`);
  }

  restartBreak(): Promise<void> {
    return this.send("POST", "/api/breaks/restart");
  }

  endProgram(name: string): Promise<void> {
    return this.send("POST", `/api/processes/${encodeURIComponent(name)}/end`);
  }

  media(command: MediaCommand): Promise<void> {
    return this.send("POST", `/api/media/${command}`);
  }

  /** `id` changes with the picture, so the browser asks for the new one. */
  coverUrl(id: string): string {
    return `${this.base}/api/media/cover?${id}`;
  }

  /** From 0 to 100. */
  setVolume(level: number): Promise<void> {
    return this.send("PUT", `/api/volume/${level}`);
  }

  mute(muted: boolean): Promise<void> {
    return this.send(muted ? "PUT" : "DELETE", "/api/volume/mute");
  }

  markTask(id: number, done: boolean): Promise<void> {
    return this.send(done ? "PUT" : "DELETE", `/api/tasks/${id}/done`);
  }

  private async send(method: string, path: string): Promise<void> {
    const res = await fetch(this.base + path, { method });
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
