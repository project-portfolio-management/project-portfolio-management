// AU-145: a finding says everything the service sends with it, in words. The rows are as `oversight.rs` builds them.
import { describe, expect, it } from "vitest";
import { findingAbout } from "../../src/lib/finding-view";

const A = "aaaaaaaa-1111-4111-8111-111111111111";
const B = "bbbbbbbb-2222-4222-8222-222222222222";
const item = { pid: A, name: "Apollo", kind: "Project" };

describe("findingAbout", () => {
  it.each([
    [
      { rule: "gate_and_release_same_actor", item, actor: "person:1" },
      "Apollo · person:1",
    ],
    [
      {
        rule: "propose_and_decide_same_actor",
        detail: "the proposal's creator also recorded `proposal_approved`",
        actor: "person:1",
        proposal_pid: A,
      },
      "proposal aaaaaaaa… · decision: approved · person:1",
    ],
    [
      {
        rule: "propose_and_decide_same_actor",
        detail: "reworded",
        actor: "person:1",
        proposal_pid: A,
      },
      "proposal aaaaaaaa… · person:1",
    ],
    [
      {
        rule: "merge_without_reason",
        main_pid: A,
        duplicate_pid: B,
        actor: null,
      },
      "bbbbbbbb… merged into aaaaaaaa…",
    ],
    [
      {
        rule: "gate_approval_without_approver",
        review_pid: B,
        gate: "g2_definition",
      },
      "gate: G2 definition · gate review bbbbbbbb…",
    ],
    [
      {
        rule: "risk_past_review_date",
        risk_pid: A,
        title: "Old wiring",
        review_date: "2026-11-02",
      },
      /^Old wiring · review date: .*2026/,
    ],
    [{ rule: "overdue_item_without_recent_gate_review", item }, "Apollo"],
    [{ rule: "something_new" }, "—"],
  ])("%j", (row, said) => {
    if (typeof said === "string") expect(findingAbout(row)).toBe(said);
    else expect(findingAbout(row)).toMatch(said);
  });
});
