import { describe, expect, it } from "vitest";
import {
  mspdiReport,
  querySearch,
  readingSearch,
  simQuery,
  timeReportSearch,
} from "../../src/lib/api/ppm-types";

describe("ppm-types wire query and import helpers", () => {
  it("shapes an MS Project import report with unmapped rows and calendar note", () => {
    const out = mspdiReport({
      dry_run: true,
      tasks_in_file: 4,
      tasks_created: 3,
      tasks_updated: 1,
      links_in_file: 2,
      links_created: 1,
      links_already_present: 1,
      unmapped: [
        { what: "calendar", uid: null, reason: "unsupported" },
        { what: "constraint", uid: 7, reason: "ignored" },
        {},
      ],
      note: "Imported.",
      calendar_imported: true,
    });
    expect(out.dry_run).toBe(true);
    expect(out.source).toBe("mspdi");
    expect(out.items_in_file).toBe(4);
    expect(out.tasks_created).toBe(3);
    expect(out.tasks_updated).toBe(1);
    expect(out.links_in_file).toBe(2);
    expect(out.links_created).toBe(1);
    expect(out.links_already_present).toBe(1);
    expect(out.unmapped).toEqual([
      { what: "calendar", key: null, reason: "unsupported" },
      { what: "constraint", key: "task 7", reason: "ignored" },
      { what: "field", key: null, reason: "" },
    ]);
    expect(out.note).toBe("Imported. The project calendar comes across.");

    const minimal = mspdiReport({ note: "Plain." });
    expect(minimal.dry_run).toBe(false);
    expect(minimal.items_in_file).toBe(0);
    expect(minimal.unmapped).toEqual([]);
    expect(minimal.note).toBe("Plain.");
    expect(mspdiReport({}).note).toBe("");
  });

  it("encodes joint simulation options including zero values and omits unset ones", () => {
    expect(simQuery({})).toBe("");
    expect(
      simQuery({
        iterations: 500,
        seed: 0,
        distribution: "pert",
        fallbackBandPercent: 0,
        currency: "GBP",
        delayCostPerDayMinor: 0,
      }),
    ).toBe(
      "?iterations=500&seed=0&distribution=pert&fallback_band_percent=0&currency=GBP&delay_cost_per_day_minor=0",
    );
  });

  it("encodes time report queries with optional filters and CSV flag", () => {
    expect(timeReportSearch({ groupBy: "plan" })).toBe("?group_by=plan");
    expect(
      timeReportSearch(
        {
          groupBy: "person",
          from: "2026-01-01",
          to: "2026-01-31",
          plan: "p1",
          person: "person:1",
        },
        true,
      ),
    ).toBe(
      "?group_by=person&from=2026-01-01&to=2026-01-31&plan=p1&person=person%3A1&format=csv",
    );
  });

  it("encodes readingSearch and querySearch keeping falsy 0/false and dropping undefined/empty", () => {
    expect(readingSearch({ a: undefined })).toBe("");
    expect(readingSearch({ limit: 0, only_open: false, skip: undefined })).toBe(
      "?limit=0&only_open=false",
    );
    expect(querySearch({ q: "", page: undefined })).toBe("");
    expect(
      querySearch({ q: "harbour", empty: "", limit: 0, active: false }),
    ).toBe("?q=harbour&limit=0&active=false");
  });
});
