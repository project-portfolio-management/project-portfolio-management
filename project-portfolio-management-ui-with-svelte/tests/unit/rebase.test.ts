// Saving one part of a page keeps what is typed in the rest (AU-180). The single value's cases are in
// `task-edit-view.test.ts`.

import { describe, expect, it } from "vitest";
import {
  rebasedChoices,
  rebasedForm,
  rebasedForms,
} from "../../src/lib/rebase";

describe("rebasedForm", () => {
  it("keeps a field that was typed in and takes what is stored for the others", () => {
    expect(
      rebasedForm(
        { a: "1", b: "2" },
        { a: "typed", b: "2" },
        { a: "1", b: "9" },
      ),
    ).toEqual({ a: "typed", b: "9" });
  });
  it("takes what the service stored for a form that was sent", () => {
    const sent = { a: " x " };
    expect(rebasedForm(sent, { a: " x " }, { a: "x" })).toEqual({ a: "x" });
  });
  it("keeps what was typed while the save was on its way", () => {
    expect(rebasedForm({ a: "x" }, { a: "xy" }, { a: "x" })).toEqual({
      a: "xy",
    });
  });
  it("compares a list by what it holds", () => {
    expect(rebasedForm({ a: ["1"] }, { a: ["1"] }, { a: ["1", "2"] })).toEqual({
      a: ["1", "2"],
    });
  });
  it("takes a field it never held", () => {
    expect(
      rebasedForm<Record<string, string>>({}, {}, { a: "stored" }),
    ).toEqual({ a: "stored" });
  });
});

describe("fields that mean something only together", () => {
  const pair = [["amount", "currency"]] as const;
  const was = { amount: "100", currency: "GBP", note: "" };
  it("stay as they were on the screen when one of them was typed in", () => {
    expect(
      rebasedForm(
        was,
        { ...was, amount: "250" },
        { amount: "90", currency: "EUR", note: "new" },
        pair,
      ),
    ).toEqual({ amount: "250", currency: "GBP", note: "new" });
    expect(
      rebasedForm(
        was,
        { ...was, currency: "USD" },
        { ...was, amount: "90" },
        pair,
      ),
    ).toEqual({ ...was, currency: "USD" });
  });
  it("both take what is stored when neither was", () => {
    const now = { amount: "90", currency: "EUR", note: "" };
    expect(rebasedForm(was, { ...was, note: "typed" }, now, pair)).toEqual({
      ...now,
      note: "typed",
    });
  });
});

describe("rebasedForms", () => {
  it("keeps each record's typed fields, takes a new record and drops one that is gone", () => {
    expect(
      rebasedForms(
        { one: { a: "1" }, gone: { a: "1" } },
        { one: { a: "typed" }, gone: { a: "typed" } },
        { one: { a: "1" }, two: { a: "2" } },
      ),
    ).toEqual({ one: { a: "typed" }, two: { a: "2" } });
  });
});

describe("rebasedChoices", () => {
  it("keeps what was ticked and unticked, over what is stored now", () => {
    expect(rebasedChoices(["a", "b"], ["b", "c"], ["a", "b", "d"])).toEqual([
      "b",
      "d",
      "c",
    ]);
  });
  it("takes what is stored when nothing was changed, in whatever order it was ticked", () => {
    expect(rebasedChoices(["a", "b"], ["b", "a"], ["d", "a"])).toEqual([
      "d",
      "a",
    ]);
  });
  it("says a choice once when it was ticked here and stored meanwhile", () => {
    expect(rebasedChoices([], ["a"], ["a"])).toEqual(["a"]);
  });
});
