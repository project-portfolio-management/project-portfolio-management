// AU-56: a grouped report run is drawn as one row per group and currency, as its CSV is.

import { describe, expect, it } from "vitest";
import { groupRows, isGrouped } from "../../src/lib/report-view";

const RUN = {
  name: "By kind",
  group_by: "kind",
  rows: 3,
  groups: [
    {
      value: "Project",
      count: 2,
      money: [
        {
          currency: "EUR",
          planned_minor: 500,
          actual_minor: 200,
          remaining_minor: 300,
          overrun: false,
          line_count: 1,
        },
        {
          currency: "GBP",
          planned_minor: 100,
          actual_minor: 150,
          remaining_minor: -50,
          overrun: true,
          line_count: 2,
        },
      ],
    },
    { value: "unspecified", count: 1, money: [] },
  ],
};

describe("grouped report runs (AU-56)", () => {
  it("tells a grouped run from a listed one", () => {
    expect(isGrouped(RUN)).toBe(true);
    expect(
      isGrouped({ name: "n", collection: "projects", rows: 0, data: [] }),
    ).toBe(false);
  });

  it("keeps currencies apart, and a group with no money keeps its row", () => {
    expect(groupRows(RUN.groups)).toEqual([
      {
        value: "Project",
        count: 2,
        currency: "EUR",
        planned: 500,
        actual: 200,
        remaining: 300,
        lines: 1,
      },
      {
        value: "Project",
        count: 2,
        currency: "GBP",
        planned: 100,
        actual: 150,
        remaining: -50,
        lines: 2,
      },
      {
        value: "unspecified",
        count: 1,
        currency: null,
        planned: null,
        actual: null,
        remaining: null,
        lines: 0,
      },
    ]);
  });
});
