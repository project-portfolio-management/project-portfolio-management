// RE-37: random moves, removals and conflicts over a small model of the service's order rules (`plan_order`,
// `plan_removals` and `order_outcome` in the service), which the hand-written cases in product-roadmap-view.test.ts
// do not reach. The sequences are the same on every run.

import { expect, it } from "vitest";
import {
  clashesOf,
  emptyPending,
  gatherMove,
  gatherRemoval,
  hasChoice,
  pendingSet,
  placementKey,
  restoreItem,
  settle,
  withPending,
  type ChangeSet,
  type Choice,
  type ConflictLine,
  type Pending,
  type RoadmapItem,
} from "../../src/lib/product-roadmap-view";

const RUNS = 20_000;
const PLACES = [null, "now", "next", "later"] as const;
type Place = (typeof PLACES)[number];
/** The saved roadmap: each placement's item ids, in order. */
type Saved = Map<string, string[]>;

let seed = 1;
let ids = 0;
/** A whole number from 0 to below `n` (mulberry32). */
function random(n: number): number {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return Math.floor((((t ^ (t >>> 14)) >>> 0) / 4294967296) * n);
}
const anyPlace = (): Place => PLACES[random(PLACES.length)]!;
const copy = (s: Saved): Saved => new Map([...s].map(([k, x]) => [k, [...x]]));
const same = (a: readonly string[], b: readonly string[]) =>
  a.length === b.length && a.every((x, n) => x === b[n]);
const placeOf = (s: Saved, x: string) =>
  [...s].find(([, ids]) => ids.includes(x))?.[0];
const asPlacement = (key: string | undefined) =>
  key === undefined || key === "none" ? null : key;

const itemsOf = (s: Saved): RoadmapItem[] =>
  PLACES.flatMap((placement) =>
    s.get(placementKey(placement))!.map((pid, position) => ({
      pid,
      public_id: pid,
      title: pid,
      description: null,
      expected_outcome: null,
      phase: null,
      tags: [],
      organization_pids: [],
      details: [],
      placement,
      position,
    })),
  );

function take(s: Saved, x: string) {
  for (const ids of s.values())
    if (ids.includes(x)) ids.splice(ids.indexOf(x), 1);
}

/** A colleague adds an item, removes one, or (mostly) moves one. */
function colleague(s: Saved) {
  const all = [...s.values()].flat();
  const what = random(10);
  const to = s.get(placementKey(anyPlace()))!;
  if (what === 0 || all.length === 0) {
    to.push(`new${ids++}`);
    return;
  }
  const x = all[random(all.length)]!;
  take(s, x);
  if (what > 1) to.splice(random(to.length + 1), 0, x);
}

/** The lead moves an item shown, removes one, or puts one back. */
function lead(p: Pending, items: RoadmapItem[]): Pending {
  const removed = Object.keys(p.removed);
  if (removed.length > 0 && random(4) === 0) return restoreItem(p, removed[0]!);
  const shown = withPending({ items }, p).items;
  if (shown.length === 0) return p;
  const { pid } = shown[random(shown.length)]!;
  return random(4) === 0
    ? gatherRemoval(
        p,
        items.find((i) => i.pid === pid)!,
      )
    : gatherMove(p, items, pid, { placement: anyPlace(), index: random(4) });
}

/** What the service answers: the conflicts, whether it refuses the set as malformed, and what it would save. */
function review(saved: Saved, set: ChangeSet) {
  const conflicts: ConflictLine[] = [];
  const removed = new Set((set.removed ?? []).map((r) => r.pid));
  for (const r of set.removed ?? []) {
    const now = placeOf(saved, r.pid);
    const current = asPlacement(now);
    if (now !== undefined && current !== r.base.placement)
      conflicts.push({
        subject: "item",
        item: r.pid,
        field: "placement",
        removed: true,
        current,
      });
  }
  const after = copy(saved);
  for (const x of removed) take(after, x);
  const kept = (ids: readonly string[]) => ids.filter((x) => !removed.has(x));
  const orders = set.order ?? [];
  const before = conflicts.length;
  for (const o of orders) {
    const key = placementKey(o.placement);
    const current = [...saved.get(key)!];
    if (same(kept(current), kept(o.value))) continue;
    if (same(kept(current), kept(o.base))) after.set(key, [...o.value]);
    else conflicts.push({ subject: "order", placement: o.placement, current });
  }
  const held = orders.flatMap((o) =>
    kept(saved.get(placementKey(o.placement))!),
  );
  const wanted = orders.flatMap((o) => o.value);
  if (conflicts.length === before) {
    const first = new Set(orders.flatMap((o) => o.base));
    for (const x of wanted)
      if (!held.includes(x) && !removed.has(x) && first.has(x)) {
        const now = placeOf(saved, x);
        conflicts.push({
          subject: "item",
          item: x,
          field: "placement",
          gone: now === undefined,
          current: asPlacement(now),
        });
      }
  }
  const malformed =
    conflicts.length === before && !same([...wanted].sort(), [...held].sort());
  return { conflicts, malformed, after };
}

it("settles every conflict into a set the service takes, with no item lost, repeated or moved back unseen", () => {
  const wrong: string[] = [];
  for (let run = 0; run < RUNS; run++) {
    const saved: Saved = new Map(
      PLACES.map((p): [string, string[]] => [placementKey(p), []]),
    );
    for (const x of "abcdef".slice(0, 2 + random(5)))
      saved.get(placementKey(anyPlace()))!.push(x);
    const read = itemsOf(saved);
    const first = new Map(read.map((i) => [i.pid, placementKey(i.placement)]));
    let p = emptyPending();
    for (let n = 1 + random(5); n > 0; n--) p = lead(p, read);
    for (let n = random(4); n > 0; n--) colleague(saved);

    // In every other run a colleague goes on editing between the conflict and the page reading again.
    const busy = run % 2 === 1;
    let shown = copy(saved);
    let told = new Set<string>();
    let answer = review(saved, pendingSet(p));
    for (let round = 0; round < 6 && answer.conflicts.length > 0; round++) {
      const clashes = clashesOf(answer.conflicts);
      const choices: Record<string, Choice> = {};
      for (const c of clashes)
        if (hasChoice(c)) choices[c.id] = random(2) ? "mine" : "saved";
      shown = copy(saved);
      // An order shown without an item the lead had there says that it has left, though not to where.
      told = new Set(
        Object.entries(p.order).flatMap(([key, o]) => {
          const c = answer.conflicts.find(
            (l) =>
              l.subject === "order" &&
              placementKey(l.placement ?? null) === key,
          );
          const current = c?.current as string[] | undefined;
          return current
            ? [...o.base, ...o.value].filter((x) => !current.includes(x))
            : [];
        }),
      );
      if (busy && round < 2)
        for (let n = random(3); n > 0; n--) colleague(saved);
      p = settle(p, itemsOf(saved), clashes, choices);
      const placed = Object.values(p.order).flatMap((o) => o.value);
      if (new Set(placed).size < placed.length)
        wrong.push(`run ${run}: an item in two orders`);
      answer = review(saved, pendingSet(p));
      // A move the lead had not been shown may be asked about next; what they settled may not.
      const settled = new Set(clashes.map((c) => c.id));
      if (!busy && clashesOf(answer.conflicts).some((c) => settled.has(c.id))) {
        wrong.push(`run ${run}: a settled conflict came back`);
        break;
      }
    }
    if (answer.malformed) wrong.push(`run ${run}: the service refuses the set`);
    if (answer.conflicts.length > 0 || answer.malformed) continue;
    for (const [key, ids] of saved)
      for (const x of ids.filter((y) => !(y in p.removed))) {
        const to = placeOf(answer.after, x);
        if (to === undefined) wrong.push(`run ${run}: ${x} is lost`);
        else if (
          to !== key &&
          (placeOf(shown, x) ?? key) !== key &&
          first.get(x) !== key &&
          !told.has(x)
        )
          wrong.push(
            `run ${run}: ${x} is moved from where nobody was shown it`,
          );
      }
  }
  expect(wrong.slice(0, 5)).toEqual([]);
});
