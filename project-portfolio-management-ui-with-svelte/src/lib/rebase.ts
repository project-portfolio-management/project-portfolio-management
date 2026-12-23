// What a form holds after someone else saved the record it was editing (AU-40, AU-75, RE-34). The cases both this and the
// service's change sets are tested with are in the service's `tests/fixtures/merge-cases.json`.

/** Whether two values are the same, lists and records by what they hold. */
export const same = (a: unknown, b: unknown): boolean =>
  JSON.stringify(a) === JSON.stringify(b);

/** A field someone edited keeps what they typed; one they left as it was (`base`) takes what is saved now (`theirs`). */
export const rebased = <T>(base: T, mine: T, theirs: T): T =>
  same(mine, base) ? theirs : mine;

/**
 * A whole form, field by field (AU-180): saving one part of a page reads the page again, and what is typed in the other
 * parts stays. `was` is what the form was last filled with. After a save, put what was sent there first: the form then
 * takes what the service stored, unless more was typed meanwhile.
 *
 * `together` names the fields that mean something only with each other, such as an amount and its currency: when one was typed in,
 * all of them stay as they were on the screen, so that a typed amount never gets a currency that someone else has just stored.
 */
export function rebasedForm<T extends object>(
  was: T,
  mine: T,
  now: T,
  together: ReadonlyArray<readonly (keyof T)[]> = [],
): T {
  const out = { ...now };
  for (const k of Object.keys(now) as (keyof T)[])
    out[k] = rebased(was[k], mine[k], now[k]);
  for (const fields of together)
    if (fields.some((k) => !same(mine[k], was[k])))
      for (const k of fields) out[k] = mine[k];
  return out;
}

/**
 * A list of choices, such as the KPIs ticked on a scorecard: what is stored `now`, with what was ticked and unticked since `was`. The
 * order in which something was ticked does not count.
 */
export const rebasedChoices = <T>(
  was: readonly T[],
  mine: readonly T[],
  now: readonly T[],
): T[] => [
  ...now.filter((x) => mine.includes(x) || !was.includes(x)),
  ...mine.filter((x) => !was.includes(x) && !now.includes(x)),
];

/** Forms by the record each is for: one not seen before takes what is stored, one no longer there goes. */
export function rebasedForms<T extends object>(
  was: Record<string, T>,
  mine: Record<string, T>,
  now: Record<string, T>,
): Record<string, T> {
  return Object.fromEntries(
    Object.entries(now).map(([id, form]) => {
      const [a, b] = [was[id], mine[id]];
      return [id, a && b ? rebasedForm(a, b, form) : form];
    }),
  );
}
