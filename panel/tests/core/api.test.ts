import { afterEach, describe, expect, it, vi } from "vitest";
import { AgentApi, NotPairedError } from "../../src/core/api";

function answer(status: number, body: unknown): void {
  vi.stubGlobal("fetch", vi.fn(async () => new Response(JSON.stringify(body), { status })));
}

describe("AgentApi", () => {
  afterEach(() => vi.unstubAllGlobals());

  it("tells a device that is not paired apart from other failures", async () => {
    answer(401, { error: "This device is not paired" });
    await expect(new AgentApi().config()).rejects.toBeInstanceOf(NotPairedError);
    await expect(new AgentApi().runAction("files")).rejects.toBeInstanceOf(NotPairedError);
    answer(500, { error: "Couldn't open Files" });
    await expect(new AgentApi().runAction("files")).rejects.toThrow("Couldn't open Files");
  });
});
