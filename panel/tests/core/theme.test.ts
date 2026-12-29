import { beforeEach, describe, expect, it } from "vitest";
import { applyTheme, startWithLastTheme } from "../../src/core/theme";

const themeFiles = import.meta.glob<string>("../../src/themes/*/tokens.css", { query: "?raw", import: "default", eager: true });
const widgetStyles = import.meta.glob<string>("../../src/widgets/*/style.css", { query: "?raw", import: "default", eager: true });
const ids = Object.keys(themeFiles).map((path) => path.split("/")[4]);

function tokens(id: string): Map<string, string> {
  const css = themeFiles[`../../src/themes/${id}/tokens.css`];
  return new Map([...css.matchAll(/(--[\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2]]));
}

function contrast(a: string, b: string): number {
  const light = (hex: string) => {
    const [r, g, blue] = [1, 3, 5].map((i) => {
      const c = parseInt(hex.slice(i, i + 2), 16) / 255;
      return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * blue;
  };
  const [dark, bright] = [light(a), light(b)].sort((x, y) => x - y);
  return (bright + 0.05) / (dark + 0.05);
}

describe.each(ids)("theme %s", (id) => {
  const theme = tokens(id);

  it("has tokens", () => expect(theme.size).toBeGreaterThan(30));

  it("sets the same tokens as Retro", () => {
    expect([...theme.keys()].sort()).toEqual([...tokens("retro").keys()].sort());
  });

  it("is known to the panel", () => {
    expect(applyTheme(id).id).toBe(id);
  });

  it("keeps icons visible on every color behind them", () => {
    const behind = [...theme.keys()].filter((name) => name.startsWith("--color-deck-"));
    for (const color of [...behind, "--color-focus", "--color-media", "--color-wellness", "--color-good", "--color-critical"]) {
      expect(contrast(theme.get("--color-icon")!, theme.get(color)!), color).toBeGreaterThanOrEqual(3);
    }
  });

  it("keeps text readable", () => {
    // Without a title bar, the name of a widget is written in its accent.
    const accents = ["cpu", "gpu", "memory", "disks", "network", "media", "ai", "focus", "calendar", "wellness"].map((name) => `--color-${name}`);
    for (const [text, background] of [
      ["--color-text", "--color-bg"],
      ["--color-text", "--color-surface"],
      ["--color-text-muted", "--color-surface"],
      ["--color-icon", "--color-warning"],
      ...(applyTheme(id).card.titleBar ? [] : accents.map((accent) => [accent, "--color-surface"])),
    ]) {
      expect(contrast(theme.get(text)!, theme.get(background)!), `${text} on ${background}`).toBeGreaterThanOrEqual(4.5);
    }
  });
});

it("widgets have no colors of their own", () => {
  const styles = Object.values(widgetStyles);
  expect(styles.length).toBeGreaterThan(0);
  for (const css of styles) {
    expect(css).not.toBe("");
    expect(css).not.toMatch(/#[0-9a-f]{3,8}\b|rgba?\(|hsla?\(/i);
  }
});

describe("applyTheme", () => {
  const shown = () => document.documentElement.dataset.theme;
  beforeEach(() => localStorage.clear());

  it("starts with the last theme, so the panel doesn't flash another one", () => {
    startWithLastTheme();
    expect(shown()).toBe("retro");
    applyTheme("modern");
    document.documentElement.dataset.theme = "";
    startWithLastTheme();
    expect(shown()).toBe("modern");
  });

  it("falls back to Retro for a theme it doesn't have", () => {
    expect(applyTheme("neon").id).toBe("retro");
    expect(applyTheme("constructor").id).toBe("retro");
  });
});
