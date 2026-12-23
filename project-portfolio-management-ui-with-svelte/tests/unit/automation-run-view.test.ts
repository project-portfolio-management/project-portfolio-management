// AU-145: what an automation's run did, in words. The reasons are read from the service's source, so a new one fails here.
import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { runDetail } from "#lib/automation-run-view.js";

const said = (detail: unknown) => runDetail(detail).text;

describe("what a run did", () => {
  it.each([
    [{ from: "todo", to: "done" }, "todo → done"],
    [{ from: null, to: "person:x" }, "— → person:x"],
    [{ recipient_ref: "person:x" }, "told: person:x"],
    [{ label: "urgent" }, "label: urgent"],
    [
      { recipient_ref: "person:x", shifts: [{}, {}] },
      "told: person:x · plans with new dates proposed: 2",
    ],
    [{ moved: ["a"], shifts: [{}, {}] }, "plans moved: 1 of 2"],
    [{ moved: [], shifts: [{}] }, "plans moved: 0 of 1"],
    [{}, "a detail this page does not know"],
    [null, "a detail this page does not know"],
  ])("%j", (detail, words) => {
    expect(said(detail)).toBe(words);
  });

  it("names the new dates of a plan that was moved, and a gap that was too short before", () => {
    const shift = {
      edge_pid: "e",
      delta_days: 5,
      proposed_start: "2026-11-02",
      proposed_end: null,
      already_violated: true,
    };
    expect(said(shift)).toMatch(
      /^new start: .*2026.*; new end: —; calendar days moved: 5 · the gap after/,
    );
    expect(said({ ...shift, already_violated: false })).not.toContain("gap");
  });

  it("has words for every reason the service writes", () => {
    const source = readFileSync(
      join(
        process.cwd(),
        "../project-portfolio-management-service-with-rust/src/controllers/automation.rs",
      ),
      "utf8",
    );
    const reasons = [...source.matchAll(/"reason": "([^"]+)"/g)].map(
      (m) => m[1]!,
    );
    expect(reasons.length).toBeGreaterThan(10);
    reasons.push("unknown action_kind `paint`");
    expect(
      reasons.filter((reason) => runDetail({ reason }).fromService),
    ).toEqual([]);
  });

  it("shows any other reason as the service's own sentence", () => {
    expect(runDetail({ reason: "database is away" })).toEqual({
      text: "database is away",
      fromService: true,
    });
  });
});
