import { describe, expect, it } from "vitest";
import {
  buildEdit,
  costReasonText,
  deltaText,
  describeEdit,
  finishText,
  isStale,
  labourUnknown,
  leftOutTexts,
} from "../../src/lib/whatif-view";

const form = (o: object) =>
  ({
    kind: "move",
    task: "",
    start: "",
    days: "",
    constraint: "",
    constraintDate: "",
    reason: "",
    from: "",
    to: "",
    linkKind: "",
    lag: "",
    link: "",
    ...o,
  }) as never;
const err = (x: unknown) => "error" in (x as object);

describe("buildEdit", () => {
  it("builds each kind", () => {
    expect(
      buildEdit(form({ kind: "move", task: "t", start: "2026-10-07" })),
    ).toEqual({ op: "move", task_pid: "t", start_date: "2026-10-07" });
    expect(buildEdit(form({ kind: "duration", task: "t", days: "0" }))).toEqual(
      { op: "duration", task_pid: "t", duration_days: 0 },
    );
    expect(buildEdit(form({ kind: "add_link", from: "a", to: "b" }))).toEqual({
      op: "add_link",
      predecessor_pid: "a",
      successor_pid: "b",
      kind: "fs",
      lag_days: 0,
    });
    expect(buildEdit(form({ kind: "remove_link", link: "l" }))).toEqual({
      op: "remove_link",
      link_pid: "l",
    });
    expect(buildEdit(form({ kind: "constraint", task: "t" }))).toEqual({
      op: "constraint",
      task_pid: "t",
      constraint_kind: null,
      constraint_date: null,
    });
  });
  it("sends a reason only with a hard constraint, and insists on it", () => {
    expect(
      buildEdit(
        form({
          kind: "constraint",
          task: "t",
          constraint: "snet",
          constraintDate: "2026-10-09",
        }),
      ),
    ).toEqual({
      op: "constraint",
      task_pid: "t",
      constraint_kind: "snet",
      constraint_date: "2026-10-09",
    });
    expect(
      err(
        buildEdit(
          form({
            kind: "constraint",
            task: "t",
            constraint: "mso",
            constraintDate: "2026-10-09",
          }),
        ),
      ),
    ).toBe(true);
    expect(
      buildEdit(
        form({
          kind: "constraint",
          task: "t",
          constraint: "mfo",
          constraintDate: "2026-10-09",
          reason: " contract ",
        }),
      ),
    ).toMatchObject({ reason: "contract" });
  });
  it("refuses what the server would", () => {
    for (const f of [
      form({ kind: "move", task: "", start: "2026-10-07" }),
      form({ kind: "move", task: "t", start: "tomorrow" }),
      form({ kind: "duration", task: "t", days: "-1" }),
      form({ kind: "duration", task: "t", days: "2.5" }),
      form({ kind: "add_link", from: "a", to: "a" }),
      form({ kind: "add_link", from: "a", to: "" }),
      form({ kind: "add_link", from: "a", to: "b", lag: "x" }),
      form({
        kind: "constraint",
        task: "t",
        constraint: "snet",
        constraintDate: "",
      }),
      form({ kind: "remove_link", link: "" }),
      form({ kind: "duration", task: "", days: "2" }),
      form({ kind: "constraint", task: "", constraint: "" }),
      form({
        kind: "constraint",
        task: "t",
        constraint: "alap",
        constraintDate: "2026-10-07",
      }),
    ])
      expect(err(buildEdit(f))).toBe(true);
  });
});

describe("words", () => {
  const name = (p: string) => ({ a: "Build", b: "Test" })[p] ?? p;
  it("describes edits", () => {
    expect(
      describeEdit({ op: "duration", task_pid: "a", duration_days: 1 }, name),
    ).toBe("Set “Build” to 1 business day");
    expect(
      describeEdit({ op: "duration", task_pid: "a", duration_days: 0 }, name),
    ).toBe("Make “Build” a milestone");
    expect(
      describeEdit(
        {
          op: "add_link",
          predecessor_pid: "a",
          successor_pid: "b",
          kind: "ss",
          lag_days: 2,
        },
        name,
      ),
    ).toBe("“Test” follows “Build” (SS, lag 2)");
    expect(
      describeEdit(
        {
          op: "constraint",
          task_pid: "a",
          constraint_kind: null,
          constraint_date: null,
        },
        name,
      ),
    ).toBe("Clear the constraint on “Build”");
  });
  it("describes a move and a removed link", () => {
    expect(
      describeEdit(
        { op: "move", task_pid: "a", start_date: "2026-10-07" },
        name,
      ),
    ).toBe("Start “Build” on 2026-10-07");
    expect(
      describeEdit({ op: "remove_link", link_pid: "12345678-90ab" }, name),
    ).toContain("12345678");
  });
  it("says when a finish appears or goes, and when the plan has changed", () => {
    expect(
      finishText({ finish: { before: null, after: "2026-10-09" } } as never),
    ).toContain("2026-10-09");
    const gone = finishText({
      finish: { before: "2026-10-09", after: null },
    } as never);
    expect(gone).toContain("no longer has");
    expect(isStale(409)).toBe(true);
    expect(isStale(422)).toBe(false);
  });
  it("states the finish plainly", () => {
    expect(
      finishText({ finish: { before: "2026-10-09", after: "2026-10-12" } }),
    ).toBe("The finish moves from 2026-10-09 to 2026-10-12.");
    expect(
      finishText({ finish: { before: "2026-10-09", after: "2026-10-09" } }),
    ).toBe("The finish stays 2026-10-09.");
    expect(finishText({ finish: { before: null, after: null } })).toMatch(
      /no finish/,
    );
  });
  it("signs money and explains absent cost", () => {
    expect(deltaText(120000, "GBP")).toBe("+£1,200.00");
    expect(deltaText(-5, "GBP")).toBe("-£0.05");
    expect(deltaText(0, "GBP")).toBe("£0.00");
    expect(
      costReasonText({ available: false, reason: "no_finance_access" }),
    ).toMatch(/finance data/);
    expect(
      costReasonText({
        available: true,
        labour: [],
        unrated_minutes_before: 0,
        unrated_minutes_after: 0,
      }),
    ).toBe("");
  });
});

// AU-170: work nobody could price is in no cost shown, so a zero beside it is not a figure.
describe("a labour cost with work left out", () => {
  const gbp = (delta_minor: number, before_minor?: number) => ({
    currency: "GBP",
    delta_minor,
    ...(before_minor === undefined
      ? {}
      : { before_minor, after_minor: before_minor + delta_minor }),
  });

  it("is not known when no amount but zero is given", () => {
    const left = { unrated_minutes_before: 480, unrated_minutes_after: 480 };
    expect(labourUnknown({ ...left, labour: [] })).toBe(true);
    expect(labourUnknown({ ...left, labour: [gbp(0)] })).toBe(true);
    expect(labourUnknown({ ...left, labour: [gbp(0, 0)] })).toBe(true);
    expect(labourUnknown({ ...left, labour: [gbp(0, 5000)] })).toBe(false);
    expect(labourUnknown({ ...left, labour: [gbp(500)] })).toBe(false);
    expect(
      labourUnknown({ labour: [gbp(0)], unplaced_minutes_before: 480 }),
    ).toBe(true);
  });

  it("is a known zero when nothing was left out", () => {
    expect(labourUnknown({ labour: [gbp(0)] })).toBe(false);
    expect(labourUnknown({ labour: [], unrated_minutes_after: 0 })).toBe(false);
    expect(leftOutTexts({ labour: [gbp(0)] })).toEqual([]);
  });

  it("says what was left out before as well as after, and when the two differ", () => {
    expect(
      leftOutTexts({ unrated_minutes_before: 480, unrated_minutes_after: 0 }),
    ).toEqual([
      "▲ Work with no rate to price it, so it is not costed: 8 h before, 0 h after.",
      "▲ The work left out is not the same before and after, so this change does not compare like with like.",
    ]);
    expect(
      leftOutTexts({ unplaced_minutes_before: 60, unplaced_minutes_after: 60 }),
    ).toEqual([
      "▲ Assigned work with no working day to price it on, so it is not costed: 1 h before, 1 h after.",
    ]);
  });
});
