import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ConnectionState } from "../../src/core/connection";
import { reportLostConnection } from "../../src/core/host";

describe("reportLostConnection", () => {
  let change: (state: ConnectionState) => void;
  const app = { connectionLost: vi.fn() };

  beforeEach(() => {
    vi.useFakeTimers();
    app.connectionLost.mockClear();
    const connection = {
      onState(listener: (s: ConnectionState) => void) {
        change = listener;
        return () => {};
      },
    };
    reportLostConnection(connection, app);
  });
  afterEach(() => vi.useRealTimers());

  it("ignores brief drops", () => {
    change("closed");
    vi.advanceTimersByTime(7000);
    change("open");
    vi.advanceTimersByTime(20000);
    expect(app.connectionLost).not.toHaveBeenCalled();
  });

  it("reports once when retries keep failing", () => {
    for (let i = 0; i < 6; i++) {
      change("closed");
      vi.advanceTimersByTime(1000);
      change("connecting");
      vi.advanceTimersByTime(1000);
    }
    expect(app.connectionLost).toHaveBeenCalledTimes(1);
  });
});
