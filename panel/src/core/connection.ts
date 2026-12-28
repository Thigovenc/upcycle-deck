import type { StreamEvent } from "./types";

type Handler = (event: StreamEvent) => void;
export type ConnectionState = "connecting" | "open" | "closed";

/** Minimal WebSocket shape, so tests can pass a fake. */
export interface SocketLike {
  readyState: number;
  onopen: ((ev: unknown) => void) | null;
  onclose: ((ev: unknown) => void) | null;
  onmessage: ((ev: { data: unknown }) => void) | null;
  send(data: string): void;
  close(): void;
}

const OPEN = 1;
/** A PC that is off or restarting may never answer; without a limit the attempt hangs for minutes. */
const CONNECT_TIMEOUT_MS = 5000;

/**
 * Keeps one WebSocket to the agent open, reconnects with backoff, subscribes to the topics
 * the widgets on screen need and hands each event to the widgets that asked for it.
 */
export class Connection {
  private socket: SocketLike | null = null;
  private readonly handlers = new Map<string, Set<Handler>>();
  private readonly stateListeners = new Set<(s: ConnectionState) => void>();
  private retryMs = 1000;
  private stopped = false;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private connectTimer: ReturnType<typeof setTimeout> | undefined;

  constructor(
    private readonly url: string,
    private readonly makeSocket: (url: string) => SocketLike = (u) => new WebSocket(u) as unknown as SocketLike,
  ) {}

  start(): void {
    this.stopped = false;
    this.open();
  }

  stop(): void {
    this.stopped = true;
    clearTimeout(this.timer);
    clearTimeout(this.connectTimer);
    this.socket?.close();
  }

  /** Listens to one topic. Returns a function that stops listening. */
  on(topic: string, handler: Handler): () => void {
    let set = this.handlers.get(topic);
    if (!set) {
      set = new Set();
      this.handlers.set(topic, set);
      this.sendSubscription();
    }
    set.add(handler);
    return () => {
      set!.delete(handler);
      if (set!.size === 0) {
        this.handlers.delete(topic);
        this.sendSubscription();
      }
    };
  }

  onState(listener: (s: ConnectionState) => void): () => void {
    this.stateListeners.add(listener);
    return () => this.stateListeners.delete(listener);
  }

  topics(): string[] {
    return [...this.handlers.keys()].sort();
  }

  private open(): void {
    this.emitState("connecting");
    const socket = this.makeSocket(this.url);
    this.socket = socket;
    this.connectTimer = setTimeout(() => socket.close(), CONNECT_TIMEOUT_MS);
    socket.onopen = () => {
      clearTimeout(this.connectTimer);
      this.retryMs = 1000;
      this.emitState("open");
      this.sendSubscription();
    };
    socket.onmessage = (ev) => this.dispatch(ev.data);
    socket.onclose = () => {
      clearTimeout(this.connectTimer);
      this.emitState("closed");
      if (this.stopped) return;
      this.timer = setTimeout(() => this.open(), this.retryMs);
      this.retryMs = Math.min(this.retryMs * 2, 10_000);
    };
  }

  private dispatch(data: unknown): void {
    if (typeof data !== "string") return;
    let event: StreamEvent;
    try {
      event = JSON.parse(data) as StreamEvent;
    } catch {
      return;
    }
    this.handlers.get(event.type)?.forEach((h) => h(event));
  }

  private sendSubscription(): void {
    if (this.socket?.readyState !== OPEN) return;
    this.socket.send(JSON.stringify({ type: "subscribe", topics: this.topics() }));
  }

  private emitState(state: ConnectionState): void {
    this.stateListeners.forEach((l) => l(state));
  }
}
