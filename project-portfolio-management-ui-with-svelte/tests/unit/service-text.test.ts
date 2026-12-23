// AU-145: a sentence the service wrote is English, and is marked as English on a page in another language.
import { describe, expect, it } from "vitest";
import { flushSync, mount, unmount } from "svelte";
import ServiceText from "#lib/components/ServiceText.svelte";
import { lineOf, read, svelteFiles } from "./svelte-ast";

/** Fields that only ever hold a sentence of the service (`note` and `reason` can also be what a person wrote). */
const SENTENCES =
  "derivation|convention|heuristic|disclaimer|appetite_note|utilization_reason|independence|fallback|shared_events_rule";

describe("a sentence of the service", () => {
  it("is marked as English, from left to right", () => {
    const target = document.createElement("p");
    const shown = mount(ServiceText, {
      target,
      props: { text: "RAG = worst of the parts" },
    });
    flushSync();
    const span = target.querySelector("span");
    expect(span?.lang).toBe("en");
    expect(span?.dir).toBe("ltr");
    expect(span?.textContent).toBe("RAG = worst of the parts");
    void unmount(shown);
  });

  it("is nothing when there is no sentence", () => {
    const target = document.createElement("p");
    const shown = mount(ServiceText, { target, props: { text: null } });
    flushSync();
    expect(target.querySelector("span")).toBeNull();
    void unmount(shown);
  });

  it("no component shows one without the mark", () => {
    // As text of its own, or handed to a text of the catalogue.
    const bare = new RegExp(
      `(?<!text=)\\{[\\w.?]+\\.(?:${SENTENCES})\\}|\\bt\\([^)]*: [a-z][\\w.?]*\\.(?:${SENTENCES})\\b`,
      "g",
    );
    const found = svelteFiles().flatMap((file) => {
      const { source } = read(file);
      return [...source.matchAll(bare)].map(
        (m) => `${file}:${lineOf(source, m.index)} ${m[0].slice(0, 80)}`,
      );
    });
    expect(found).toEqual([]);
  });
});
