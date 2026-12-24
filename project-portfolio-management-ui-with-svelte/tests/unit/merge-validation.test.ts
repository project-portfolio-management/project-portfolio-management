// Unit tests for the merge guard: the pure validateMerge() helper that
// routes/plans/merge/+page.svelte calls before POSTing a merge. It returns
// an i18n KEY (the page renders it through `translate`), so these pin the
// keys rather than English sentences.
import { describe, expect, it } from "vitest";
import {
  mergeRefusalKey,
  samePid,
  validateMerge,
} from "../../src/lib/components/merge-validation";
import { translate } from "#lib/i18n.svelte.js";
import { LOCALES } from "#lib/locales.js";

describe("validateMerge", () => {
  // A missing survivor pid blocks the merge.
  it("requires a main pid", () => {
    expect(validateMerge("", "dup-1")).toBe("merge.bothIdsRequired");
  });

  // A missing duplicate pid blocks the merge.
  it("requires a duplicate pid", () => {
    expect(validateMerge("main-1", "")).toBe("merge.bothIdsRequired");
  });

  // The two pids must differ — the service answers 422 on a self-merge,
  // and this catches it before the round trip.
  it("rejects identical main and duplicate pids", () => {
    expect(validateMerge("same", "same")).toBe("merge.mustDiffer");
  });

  // The service reads a pid with any case, braces, a urn prefix or no hyphens as the same UUID.
  it("rejects the same pid written two ways", () => {
    const pid = "3f2c6b7e-0000-4000-8000-0000000000a1";
    for (const other of [
      pid.toUpperCase(),
      `{${pid}}`,
      `urn:uuid:${pid}`,
      pid.replace(/-/g, ""),
    ]) {
      expect(validateMerge(pid, other), other).toBe("merge.mustDiffer");
    }
    expect(samePid(pid, "3f2c6b7e-0000-4000-8000-0000000000a2")).toBe(false);
  });

  // Two distinct, present pids pass the guard.
  it("accepts two distinct pids", () => {
    expect(validateMerge("main-1", "dup-1")).toBeNull();
  });
});

// AU-71: a merge refused because the combined plan is past a cap gets its own sentence, in every catalogue.
describe("mergeRefusalKey", () => {
  it("names the too-long and the linked refusal, and nothing else", () => {
    expect(mergeRefusalKey(422)).toBe("merge.tooLong");
    expect(mergeRefusalKey(409)).toBe("merge.linked");
    for (const status of [400, 403, 404, 500]) {
      expect(mergeRefusalKey(status)).toBeNull();
    }
  });

  it("has a sentence of its own in every locale", () => {
    for (const [key, word] of [
      ["merge.tooLong", "Shorten"],
      ["merge.linked", "linked to the duplicate"],
    ] as const) {
      const english = translate(key, "en-001");
      expect(english).toContain(word);
      for (const locale of LOCALES) {
        const text = translate(key, locale);
        expect(text, locale).not.toBe(key);
        if (!locale.startsWith("en")) expect(text, locale).not.toBe(english);
      }
    }
  });
});
