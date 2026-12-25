// AU-139: why a scenario cannot be chosen, in words. The service's sentences are read from its source, so a changed one fails here.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { memberList, violationWords } from "#lib/scenario-view.js";

const A = "aaaaaaaa-1111-4111-8111-111111111111";
const names = new Map([[A, "Bed boards"]]);

describe("a broken constraint", () => {
  const source = readFileSync(
    "../project-portfolio-management-service-with-rust/domain/src/strategy.rs",
    "utf8",
  );
  const sentences = [
    ...source.matchAll(/violations\.push\(format!\(\s*"([^"]+)"/g),
  ].map((m) => m[1]!);

  it("has words for each sentence the service writes", () => {
    expect(sentences).toHaveLength(3);
    const said = sentences.map((s) =>
      violationWords(
        s
          .replace("{total}", "150000")
          .replace("{cap}", "100000")
          .replace("{cap_currency}", "GBP")
          .replace("{gone}", A)
          .replace("{required}", "bbbbbbbb-1111-4111-8111-111111111111"),
        names,
      ),
    );
    expect(said).toEqual(
      [
        "The planned cost, £1,500.00, is over the cap of £1,000.00.",
        "Bed boards was deleted. It is in no figure, and the scenario cannot be committed: make it again without it.",
        "#bbbbbbbb must be included, and is not.",
      ].map((text) => ({ text, fromService: false })),
    );
  });

  it("does not say that a scenario committed already cannot be committed", () => {
    expect(
      violationWords(`member ${A} is missing: it was deleted`, names, {
        draft: false,
      }).text,
    ).toBe("Bed boards has been deleted. It is in no figure.");
  });

  it("stays the service's sentence when it is not one of them", () => {
    expect(violationWords("a later rule", names)).toEqual({
      text: "a later rule",
      fromService: true,
    });
  });
});

describe("the members typed for a scenario (AU-202)", () => {
  it("are apart by spaces, commas or lines", () => {
    expect(memberList(" a, b\nc  d,,")).toEqual({
      pids: ["a", "b", "c", "d"],
      twice: [],
    });
    expect(memberList(" ")).toEqual({ pids: [], twice: [] });
  });
  it("are told when one is named twice, also in capitals, each once", () => {
    expect(memberList("ab,cd,AB ab,cd,ef").twice).toEqual(["ab", "cd"]);
  });
});
