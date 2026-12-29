import "./style.css";
import type { MediaCommand } from "../../core/api";
import type { WidgetDefinition } from "../../core/registry";
import type { MediaState } from "../../core/types";

const icon = (paths: string) =>
  `<svg viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${paths}</svg>`;
const PREVIOUS = icon('<path d="M18 6v12l-9-6zM6 6v12"/>');
const NEXT = icon('<path d="M6 6v12l9-6zM18 6v12"/>');
const PLAY = icon('<path d="M8 5l11 7-11 7z"/>');
const PAUSE = icon('<path d="M8 6v12M16 6v12" stroke-width="4"/>');
const NOTE = icon('<path d="M9 18V6l10-2v12" fill="none"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/>');
const SPEAKER = '<path d="M4 9.5v5h3.5L12 19V5L7.5 9.5z"/>';
const LOUD = icon(`${SPEAKER}<path d="M15.5 9a4.5 4.5 0 010 6M18 6.5a8 8 0 010 11" fill="none"/>`);
const MUTED = icon(`${SPEAKER}<path d="M16 9.5l5 5M21 9.5l-5 5" fill="none"/>`);

/** After moving the slider, the PC's answers are about older positions for this long. */
const SETTLE_MS = 1500;

/** What the PC is playing, with its controls and the volume. */
export const mediaWidget: WidgetDefinition = {
  id: "media",
  name: "Media",
  title: () => "player.exe",
  needs: ["media"],
  defaultSize: { w: 2, h: 2 },
  minSize: { w: 2, h: 2 },
  create(body, ctx) {
    body.innerHTML = `
      <div class="media">
        <div class="media__now">
          <div class="media__cover">${NOTE}<img alt="" hidden /></div>
          <div class="media__text">
            <div class="media__title" data-title>Waiting for the PC…</div>
            <div class="media__artist" data-artist></div>
          </div>
        </div>
        <div class="media__buttons">
          <button type="button" class="push" data-command="previous" aria-label="Previous" disabled>${PREVIOUS}</button>
          <button type="button" class="push push--main" data-command="toggle" aria-label="Play" disabled>${PLAY}</button>
          <button type="button" class="push" data-command="next" aria-label="Next" disabled>${NEXT}</button>
        </div>
        <div class="media__volume">
          <button type="button" class="push" data-mute aria-label="Mute" aria-pressed="false" disabled>${LOUD}</button>
          <input type="range" min="0" max="100" value="0" aria-label="Volume" disabled />
          <span data-level>--</span>
        </div>
      </div>`;
    const find = <T extends HTMLElement>(what: string) => body.querySelector<T>(what)!;
    const title = find("[data-title]");
    const artist = find("[data-artist]");
    const image = find<HTMLImageElement>("img");
    const [previous, toggle, next] = ["previous", "toggle", "next"].map((c) => find<HTMLButtonElement>(`[data-command=${c}]`));
    const mute = find<HTMLButtonElement>("[data-mute]");
    const slider = find<HTMLInputElement>("input");
    const level = find("[data-level]");
    let state: MediaState | undefined;
    let cover: string | null = null;
    let movedAt = -SETTLE_MS;

    const failed = (err: unknown) => ctx.toast(err instanceof Error ? err.message : "Could not reach the player", "error");
    const showLevel = (value: number) => {
      level.textContent = String(value);
      slider.style.setProperty("--level", `${value}%`);
    };

    const off = ctx.connection.on("media", (event) => {
      if (event.type !== "media") return;
      const { track, volume } = event;
      state = event;
      title.textContent = track ? track.title || "Unknown title" : "Nothing is playing";
      artist.textContent = track?.artist ?? "";
      toggle.disabled = !track;
      previous.disabled = !track?.can_previous;
      next.disabled = !track?.can_next;
      toggle.innerHTML = track?.playing ? PAUSE : PLAY;
      toggle.setAttribute("aria-label", track?.playing ? "Pause" : "Play");
      if (cover !== (track?.cover ?? null)) {
        cover = track?.cover ?? null;
        image.hidden = true;
        if (cover) image.src = ctx.api.coverUrl(cover);
      }

      mute.disabled = !volume;
      slider.disabled = !volume;
      mute.innerHTML = volume?.muted ? MUTED : LOUD;
      mute.setAttribute("aria-pressed", String(volume?.muted ?? false));
      if (!volume) level.textContent = "--";
      else if (performance.now() - movedAt >= SETTLE_MS) {
        slider.value = String(volume.level);
        showLevel(volume.level);
      }
    });
    image.addEventListener("load", () => {
      image.hidden = false;
    });

    for (const button of [previous, toggle, next]) {
      button.addEventListener("click", () => {
        ctx.api.media(button.dataset.command as MediaCommand).catch(failed);
      });
    }
    mute.addEventListener("click", () => {
      ctx.api.mute(!state?.volume?.muted).catch(failed);
    });

    // A finger moves faster than the PC answers: one request at a time, always with the latest position.
    let wanted: number | null = null;
    let sending = false;
    const send = async () => {
      if (sending) return;
      sending = true;
      try {
        while (wanted !== null) {
          const value = wanted;
          wanted = null;
          await ctx.api.setVolume(value);
        }
      } catch (err) {
        wanted = null;
        failed(err);
      } finally {
        sending = false;
      }
    };
    slider.addEventListener("input", () => {
      movedAt = performance.now();
      wanted = Number(slider.value);
      showLevel(wanted);
      void send();
    });
    return { destroy: off };
  },
};
