// AU-163: a check-in at 0% confidence was saved as "not given", because 0 was taken for false.
import { describe, expect, it, vi } from "vitest";
import { flushSync, mount, unmount } from "svelte";
import ObjectiveCard from "../../src/lib/components/ObjectiveCard.svelte";

const item = {
  objective: {
    pid: "o1",
    title: "Ship weekly",
    description: null,
    period: null,
  },
  score_basis_points: null,
  measured: false,
  single_currency: true,
  key_results: [
    {
      key_result: {
        pid: "k1",
        title: "Deploys a week",
        direction: "increase",
        metric: "number",
        start_value: 0,
        current_value: 1,
        target_value: 5,
        tolerance: null,
        unit: null,
      },
      progress_basis_points: 2000,
      latest_check_in: null,
    },
  ],
};

describe("a key result's check-in", () => {
  it.each([
    ["0", 0],
    ["70", 70],
    ["", null],
  ])("with confidence typed as %j is sent as %j", async (typed, sent) => {
    const checkIn = vi.fn().mockResolvedValue({});
    const root = document.createElement("div");
    document.body.append(root);
    const card = mount(ObjectiveCard as never, {
      target: root,
      props: { item, ppm: { checkIn }, onchange: vi.fn(), onerror: vi.fn() },
    });
    flushSync();
    const form = [...root.querySelectorAll("form")].find((f) =>
      f.textContent?.includes("Confidence"),
    )!;
    const [value, confidence] = form.querySelectorAll<HTMLInputElement>(
      'input[type="number"]',
    );
    const type = (box: HTMLInputElement, text: string) => {
      box.value = text;
      box.dispatchEvent(new Event("input", { bubbles: true }));
    };
    type(value!, "0");
    type(confidence!, "5");
    type(confidence!, typed);
    form.dispatchEvent(
      new Event("submit", { bubbles: true, cancelable: true }),
    );
    await vi.waitFor(() => expect(checkIn).toHaveBeenCalled());
    expect(checkIn).toHaveBeenCalledWith("k1", {
      value: 0,
      confidence: sent,
      note: null,
    });
    await unmount(card);
    root.remove();
  });
});
