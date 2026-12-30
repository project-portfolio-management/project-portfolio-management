import { describe, expect, it } from "vitest";
import { demoHref, FEATURES, GROUPS } from "../../src/lib/demo-tour";
import { PAGES_EN } from "../../src/lib/i18n-pages";

describe("demo-tour", () => {
  it("lists unique features under known groups with English catalogue strings", () => {
    const pages: Record<string, string> = PAGES_EN;
    const groups = new Set<string>(GROUPS);
    const ids = new Set<string>();
    for (const g of GROUPS) {
      expect(pages[`p.demo.g_${g}`], `missing group ${g}`).toBeTruthy();
    }
    for (const f of FEATURES) {
      expect(groups.has(f.group), `unknown group ${f.group}`).toBe(true);
      expect(ids.has(f.id), `duplicate id ${f.id}`).toBe(false);
      ids.add(f.id);
      expect(f.href.startsWith("/")).toBe(true);
      const key = f.id.replaceAll("-", "_");
      expect(pages[`p.demo.f_${key}_t`], `missing title ${f.id}`).toBeTruthy();
      expect(pages[`p.demo.f_${key}_d`], `missing desc ${f.id}`).toBeTruthy();
    }
  });

  it("substitutes {N} with the North Line plan pid and returns null when absent", () => {
    const plain = FEATURES.find((f) => f.id === "plans")!;
    const planScoped = FEATURES.find((f) => f.id === "board")!;
    expect(demoHref(plain, null)).toBe("/plans");
    expect(demoHref(plain, "plan-north")).toBe("/plans");
    expect(demoHref(planScoped, null)).toBeNull();
    expect(demoHref(planScoped, "plan-north")).toBe("/plans/plan-north/board");
  });
});
