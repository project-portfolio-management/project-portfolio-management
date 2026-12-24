// Pure guard for the merge page, extracted from `routes/plans/merge` so it
// can be unit-tested without mounting the component. Two pre-merge checks:
// both pids are required, and they must differ (the service itself answers
// `422` on a self-merge — catching it here saves the round trip and states
// the reason in the operator's own language).
//
// Returns an i18n KEY rather than a sentence, so the page renders the
// message through `t()` in the selected locale.

import type { StringKey } from "#lib/i18n.svelte.js";

/**
 * Validate a merge request's pids before issuing the POST.
 *
 * @param mainId - The surviving plan's pid.
 * @param duplicateId - The plan to fold in and soft-delete.
 * @returns An i18n key naming the problem, or `null` when the pair is valid.
 */
export function validateMerge(
  mainId: string,
  duplicateId: string,
): StringKey | null {
  if (!mainId || !duplicateId) return "merge.bothIdsRequired";
  if (samePid(mainId, duplicateId)) return "merge.mustDiffer";
  return null;
}

/**
 * Whether two typed pids name the same plan as the service reads them: case, braces, a `urn:uuid:` prefix and
 * hyphens do not matter to its UUID parser, so `{3F2C…}` and `3f2c…` are one plan (AU-71's review).
 */
export function samePid(a: string, b: string): boolean {
  const norm = (s: string) =>
    s
      .trim()
      .toLowerCase()
      .replace(/^urn:uuid:/, "")
      .replace(/[{}-]/g, "");
  return norm(a) === norm(b);
}

/**
 * The page's own message for a merge the service refused, when it has one (AU-71).
 *
 * Equal pids, however they are written, never reach the service (`validateMerge`, `samePid`), so a `422` from a
 * merge is the combined plan failing create's field checks: the two plans together hold more than one plan may
 * (AU-59). A `409` says that other plans are linked to the duplicate or to its tasks (AU-113); a retry is as good when they were removed at that
 * very moment. Should the service add
 * another `422` or `409` to merge, this must learn to tell them apart.
 *
 * @param status - The HTTP status of the refusal.
 * @returns An i18n key, or `null` to fall back to the general message for that status.
 */
export function mergeRefusalKey(status: number): StringKey | null {
  if (status === 422) return "merge.tooLong";
  return status === 409 ? "merge.linked" : null;
}
