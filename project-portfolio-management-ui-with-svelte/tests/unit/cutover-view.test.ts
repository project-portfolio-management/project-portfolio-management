// NC-1 slice 11 (EX-6): a cutover's stop criteria as the service keeps them, and its rules said first.
import { describe, expect, it } from "vitest";
import {
  criteriaProblem,
  parseCriteria,
  sameCriteria,
  signatureRows,
  DIGEST_SHOWN,
} from "../../src/lib/cutover-view";

describe("stop criteria", () => {
  it("are one per line, trimmed, with blank lines dropped", () => {
    expect(
      parseCriteria("  Rollback rehearsed \n\n Fares checked\n  "),
    ).toEqual(["Rollback rehearsed", "Fares checked"]);
  });
  it("number 1 to 30", () => {
    expect(criteriaProblem([])).toEqual({ key: "p.cutover.problem_count" });
    expect(
      criteriaProblem(Array.from({ length: 31 }, (_, i) => `Criterion ${i}`)),
    ).toEqual({ key: "p.cutover.problem_count" });
    expect(
      criteriaProblem(Array.from({ length: 30 }, (_, i) => `Criterion ${i}`)),
    ).toBeNull();
  });
  it("are each 5 to 500 characters, counted as characters, naming the first line that is not", () => {
    expect(criteriaProblem(["Rollback rehearsed", "ok"])).toEqual({
      key: "p.cutover.problem_length",
      line: 2,
    });
    expect(criteriaProblem(["x".repeat(501)])).toEqual({
      key: "p.cutover.problem_length",
      line: 1,
    });
    expect(criteriaProblem(["😀😀😀😀😀"])).toBeNull();
    expect(criteriaProblem(["x".repeat(500)])).toBeNull();
  });
  it("compare in order", () => {
    expect(sameCriteria(["a", "b"], ["a", "b"])).toBe(true);
    expect(sameCriteria(["a", "b"], ["b", "a"])).toBe(false);
    expect(sameCriteria(["a"], ["a", "b"])).toBe(false);
  });
});

describe("signatureRows (OA-2)", () => {
  it("lists every signature with its time, a short digest and whether it is still for the evidence", () => {
    const rows = signatureRows([
      {
        role: "lead",
        signed_at: "2026-10-20T09:00:00Z",
        evidence_digest: "a".repeat(64),
        current: false,
      },
      {
        role: "lead",
        signed_at: "2026-10-21T09:00:00Z",
        evidence_digest: "b".repeat(64),
        current: true,
      },
      { role: "supplier", evidence_digest: null, current: null },
    ]);
    expect(rows.map((r) => r.state)).toEqual(["stale", "current", "unknown"]);
    expect(rows[0]?.digest).toBe("a".repeat(DIGEST_SHOWN));
    expect(rows[1]?.signed_at).toBe("2026-10-21T09:00:00Z");
    expect(rows[2]?.digest).toBeNull();
    expect(new Set(rows.map((r) => r.id)).size).toBe(3);
  });
});
