import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { Connection, type SocketLike } from "../../src/core/connection";

class FakeSocket implements SocketLike {
  readyState = 0;
  onopen: ((ev: unknown) => void) | null = null;
  onclose: ((ev: unknown) => void) | null = null;
  onmessage: ((ev: { data: unknown }) => void) | null = null;
  sent: string[] = [];
  send(data: string) {
    this.sent.push(data);
  }
  close() {
    this.readyState = 3;
    this.onclose?.({});
  }
  open() {
    this.readyState = 1;
    this.onopen?.({});
  }
  receive(obj: unknown) {
    this.onmessage?.({ data: JSON.stringify(obj) });
  }
}

describe("Connection", () => {
  let sockets: FakeSocket[];
  let connection: Connection;

  beforeEach(() => {
    vi.useFakeTimers();
    sockets = [];
    connection = new Connection("ws://test/api/stream", () => {
      const s = new FakeSocket();
      sockets.push(s);
      return s;
    });
  });

  afterEach(() => {
    connection.stop();
    vi.useRealTimers();
  });

  it("subscribes to the topics widgets listen to once the socket opens", () => {
    connection.on("stats.cpu", () => {});
    connection.start();
    sockets[0].open();
    expect(JSON.parse(sockets[0].sent[sockets[0].sent.length - 1])).toEqual({ type: "subscribe", topics: ["stats.cpu"] });
  });

  it("hands each event only to the handlers of its topic", () => {
    const cpu = vi.fn();
    connection.on("stats.cpu", cpu);
    connection.start();
    sockets[0].open();
    sockets[0].receive({ type: "stats.cpu", name: "CPU", usage: 12, cores: [] });
    sockets[0].receive({ type: "media", title: "Song" });
    expect(cpu).toHaveBeenCalledTimes(1);
    expect(cpu.mock.calls[0][0].usage).toBe(12);
  });

  it("updates the subscription when the last listener leaves", () => {
    connection.start();
    sockets[0].open();
    const off = connection.on("stats.cpu", () => {});
    off();
    expect(JSON.parse(sockets[0].sent[sockets[0].sent.length - 1]).topics).toEqual([]);
  });

  it("reconnects with a growing delay", () => {
    connection.start();
    sockets[0].close();
    vi.advanceTimersByTime(999);
    expect(sockets).toHaveLength(1);
    vi.advanceTimersByTime(1);
    expect(sockets).toHaveLength(2);
    sockets[1].close();
    vi.advanceTimersByTime(1999);
    expect(sockets).toHaveLength(2);
    vi.advanceTimersByTime(1);
    expect(sockets).toHaveLength(3);
  });

  it("gives up on an attempt that never answers and tries again", () => {
    connection.start();
    vi.advanceTimersByTime(5000);
    expect(sockets[0].readyState).toBe(3);
    vi.advanceTimersByTime(1000);
    expect(sockets).toHaveLength(2);
    sockets[1].open();
    vi.advanceTimersByTime(60_000);
    expect(sockets[1].readyState).toBe(1);
    expect(sockets).toHaveLength(2);
  });

  it("ignores malformed messages", () => {
    const cpu = vi.fn();
    connection.on("stats.cpu", cpu);
    connection.start();
    sockets[0].open();
    sockets[0].onmessage?.({ data: "not json" });
    expect(cpu).not.toHaveBeenCalled();
  });
});
