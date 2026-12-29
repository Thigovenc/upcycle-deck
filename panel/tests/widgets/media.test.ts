import { expect, it, vi } from "vitest";
import { AgentApi } from "../../src/core/api";
import type { WidgetContext } from "../../src/core/registry";
import type { MediaState, StreamEvent } from "../../src/core/types";
import { mediaWidget } from "../../src/widgets/media";

const track = { title: "<i>Song", artist: "Band", playing: true, can_next: true, can_previous: false, cover: "abc" };
const playing: MediaState = { type: "media", track, volume: { level: 40, muted: false } };

function show(setVolume = vi.fn(async (_: number) => {})) {
  let send!: (event: StreamEvent) => void;
  const body = document.createElement("div");
  const api = { media: vi.fn(async () => {}), mute: vi.fn(async () => {}), setVolume, coverUrl: (id: string) => new AgentApi().coverUrl(id) };
  const toast = vi.fn();
  const connection = { on: (_: string, handler: typeof send) => ((send = handler), () => {}) };
  mediaWidget.create(body, { connection, api, toast } as unknown as WidgetContext);
  const button = (label: string) => body.querySelector<HTMLButtonElement>(`[aria-label="${label}"]`);
  return { body, api, toast, button, slider: body.querySelector("input")!, send: (event: MediaState) => send(event) };
}

it("shows what is playing and controls it", () => {
  const { body, api, button, send, slider } = show();
  send(playing);
  expect(body.querySelector("[data-title]")!.textContent).toBe("<i>Song");
  expect(body.querySelector("img")!.getAttribute("src")).toBe("/api/media/cover?abc");
  expect(slider.value).toBe("40");
  expect(button("Previous")!.disabled).toBe(true);
  button("Pause")!.click();
  button("Next")!.click();
  expect(api.media.mock.calls).toEqual([["toggle"], ["next"]]);
  button("Mute")!.click();
  expect(api.mute).toHaveBeenCalledWith(true);
});

it("says when nothing is playing", () => {
  const { body, button, slider, send } = show();
  send(playing);
  send({ type: "media", track: null, volume: null });
  expect(body.textContent).toContain("Nothing is playing");
  expect(button("Play")!.disabled).toBe(true);
  expect(slider.disabled).toBe(true);
  expect(body.querySelector("img")!.hidden).toBe(true);
});

it("sends one volume at a time, ending with the last", async () => {
  let answer!: () => void;
  const setVolume = vi.fn((_: number) => new Promise<void>((resolve) => (answer = resolve)));
  const { slider, send, body } = show(setVolume);
  send(playing);
  for (const value of ["50", "60", "70"]) {
    slider.value = value;
    slider.dispatchEvent(new Event("input"));
  }
  expect(setVolume.mock.calls).toEqual([[50]]);
  answer();
  await vi.waitFor(() => expect(setVolume.mock.calls).toEqual([[50], [70]]));
  // The PC still talks about an older position.
  send({ ...playing, volume: { level: 50, muted: false } });
  expect(slider.value).toBe("70");
  expect(body.querySelector("[data-level]")!.textContent).toBe("70");
});
