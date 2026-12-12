// Cutover stop criteria (EX-6, NC-1 slice 11): the service's rules, said before anything is sent. A decision has 1 to
// 30 stop criteria, each 5 to 500 characters after trimming; they can be changed only while the decision is a draft.

/** The fewest and most stop criteria a decision may have, and each criterion's shortest and longest length. */
export const CRITERIA_MIN = 1;
export const CRITERIA_MAX = 30;
export const CRITERION_MIN = 5;
export const CRITERION_MAX = 500;

/** One criterion per line, trimmed, blank lines dropped, as the service will keep them. */
export function parseCriteria(text: string): string[] {
  return text
    .split("\n")
    .map((l) => l.trim())
    .filter(Boolean);
}

/** The catalogue key of the first rule `criteria` breaks, with the line it breaks it on, or `null`. */
export function criteriaProblem(
  criteria: string[],
):
  | { key: "p.cutover.problem_count" }
  | { key: "p.cutover.problem_length"; line: number }
  | null {
  if (criteria.length < CRITERIA_MIN || criteria.length > CRITERIA_MAX)
    return { key: "p.cutover.problem_count" };
  const i = criteria.findIndex(
    (c) => [...c].length < CRITERION_MIN || [...c].length > CRITERION_MAX,
  );
  return i >= 0 ? { key: "p.cutover.problem_length", line: i + 1 } : null;
}

/** Whether `next` is the same list, in the same order, as `current`. */
export function sameCriteria(current: string[], next: string[]): boolean {
  return (
    current.length === next.length && current.every((c, i) => c === next[i])
  );
}

/** The first characters of an evidence digest shown on screen and in the pack; enough to compare by eye. */
export const DIGEST_SHOWN = 12;

/** One co-signature as the screen lists it (OA-2). */
export interface SignatureRow {
  id: string;
  role: string;
  signed_at: string | null;
  digest: string | null;
  /** `current`: for the evidence as it stands; `stale`: given before it changed; `unknown`: signed before digests were kept. */
  state: "current" | "stale" | "unknown";
}

/** Every co-signature, oldest first, with its time, a short digest and whether it is still for the evidence. */
export function signatureRows(
  signed: {
    role: string;
    signed_at?: string;
    evidence_digest?: string | null;
    current?: boolean | null;
  }[],
): SignatureRow[] {
  return signed.map((s, i) => ({
    id: `${i}`,
    role: s.role,
    signed_at: s.signed_at ?? null,
    digest: s.evidence_digest ? s.evidence_digest.slice(0, DIGEST_SHOWN) : null,
    state:
      s.current === true
        ? "current"
        : s.current === false
          ? "stale"
          : "unknown",
  }));
}
