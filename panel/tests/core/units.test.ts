import { expect, it } from "vitest";
import { size } from "../../src/core/units";

it("writes sizes people can read", () => {
  const cases: [number, string][] = [
    [0, "0 KB"],
    [350 * 1024, "350 KB"],
    [1010 * 1024, "1.0 MB"],
    [16_500_000_000, "15.4 GB"],
    [512_000_000_000, "477 GB"],
    [2_000_000_000_000, "1.8 TB"],
  ];
  for (const [bytes, text] of cases) expect(size(bytes).join(" ")).toBe(text);
});
