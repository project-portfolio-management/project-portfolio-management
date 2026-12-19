import { describe, expect, it } from "vitest";
import { planDate } from "#lib/plan-date.js";

describe("planDate", () => {
  it("takes what the service takes (AU-29)", () => {
    for (const text of [
      "",
      " ",
      "2026",
      "2026-09",
      " 2026-09-15 ",
      "2028-02-29",
    ])
      expect(planDate(text), text).toBe(true);
    for (const text of [
      "2026-13",
      "2026-00",
      "2026-02-29",
      "2026-9",
      "2026-Q3",
      "26",
      "2026-09-15T00:00:00Z",
      "soon",
    ])
      expect(planDate(text), text).toBe(false);
  });
});
