// What a form holds after someone else saved the record it was editing (AU-40, AU-75, RE-34). The cases both this and the
// service's change sets are tested with are in the service's `tests/fixtures/merge-cases.json`.

/** Whether two values are the same, lists and records by what they hold. */
const same = (a: unknown, b: unknown): boolean =>
  JSON.stringify(a) === JSON.stringify(b);

/** A field someone edited keeps what they typed; one they left as it was (`base`) takes what is saved now (`theirs`). */
export const rebased = <T>(base: T, mine: T, theirs: T): T =>
  same(mine, base) ? theirs : mine;
