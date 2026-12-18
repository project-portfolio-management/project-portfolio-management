// RE-34: the merge cases the service's change sets are tested with (`tests/fixtures/merge-cases.json` of the service), run
// through the forms' rebase, through what the roadmap page gathers to send, and through the plan form itself.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { fireEvent, render } from "@testing-library/svelte";
import { ApiError } from "#lib/api/client.js";
import type { Plan } from "#lib/api/types.js";
import PlanForm from "#lib/components/PlanForm.svelte";
import {
  emptyPending,
  gatherItem,
  type ItemBody,
  type RoadmapItem,
} from "#lib/product-roadmap-view.js";
import { rebased } from "#lib/rebase.js";

interface MergeCase {
  name: string;
  field: string;
  base: unknown;
  mine: unknown;
  theirs: unknown;
  /** `mine`, `theirs` (I did not edit it), or `choose`: both edited it, so nothing is written unasked. */
  expected: "mine" | "theirs" | "choose";
}

const cases = JSON.parse(
  readFileSync(
    "../project-portfolio-management-service-with-rust/tests/fixtures/merge-cases.json",
    "utf8",
  ),
) as MergeCase[];

describe("the shared merge cases (RE-34)", () => {
  it.each(cases)("a form rebased: $name", (c) => {
    // Where both edited it the form keeps what was typed, says the save was refused, and saves only when asked again.
    expect(rebased(c.base, c.mine, c.theirs)).toEqual(
      c.expected === "theirs" ? c.theirs : c.mine,
    );
  });

  it.each(cases)("what the roadmap page sends: $name", (c) => {
    const read = { pid: "i1", [c.field]: c.base } as unknown as RoadmapItem;
    const body = { [c.field]: c.mine } as ItemBody;
    const sent = gatherItem(emptyPending(), read, body).items["i1"]?.[c.field];
    expect(sent).toEqual(
      c.expected === "theirs" ? undefined : { base: c.base, value: c.mine },
    );
  });

  const texts = cases.filter((c) => !Array.isArray(c.base));
  it.each(texts)("the plan form saved again after a 409: $name", async (c) => {
    const text = (v: unknown) => (v ?? null) as string | null;
    const sent: Plan[] = [];
    const { container, getByLabelText } = render(PlanForm, {
      initial: { name: "Apollo", code: text(c.base) } as Plan,
      onsubmit: async (record: Plan) => {
        sent.push(record);
        if (sent.length === 1) throw new ApiError(409, "Conflict", "moved");
      },
      onconflict: async () =>
        ({ name: "Artemis", code: text(c.theirs) }) as Plan,
    });
    if (c.mine !== c.base)
      await fireEvent.input(getByLabelText("Code"), {
        target: { value: text(c.mine) ?? "" },
      });
    const form = container.querySelector("form")!;
    await fireEvent.submit(form);
    await expect.poll(() => sent.length).toBe(1);
    await expect
      .poll(() => container.querySelector('[role="alert"]'))
      .toBeTruthy();
    await fireEvent.submit(form);
    await expect.poll(() => sent.length).toBe(2);
    expect(sent[1]?.code).toBe(c.expected === "theirs" ? c.theirs : c.mine);
    expect(sent[1]?.name).toBe("Artemis");
  });
});
