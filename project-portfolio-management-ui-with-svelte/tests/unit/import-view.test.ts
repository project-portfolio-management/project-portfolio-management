import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import type {
  MspdiBatchAnswer,
  TrackerImportReport,
} from "../../src/lib/api/ppm";
import {
  actionLabel,
  fileKey,
  plansMade,
  rememberMade,
  summaryText,
  unmappedGroups,
} from "../../src/lib/import-view";
import { ApiClient } from "../../src/lib/api/client";

const report = (
  over: Partial<TrackerImportReport> = {},
): TrackerImportReport => ({
  dry_run: true,
  source: "jira",
  items_in_file: 5,
  tasks_created: 3,
  tasks_updated: 2,
  links_in_file: 1,
  links_created: 0,
  links_already_present: 0,
  unmapped: [],
  note: "",
  ...over,
});

describe("the preview in words", () => {
  it("speaks in the conditional before and the past after", () => {
    expect(summaryText(report())).toBe(
      "Would create 3 tasks and update 2; 1 dependency.",
    );
    expect(summaryText(report({ dry_run: false, links_created: 2 }))).toBe(
      "Created 3 tasks and updated 2; 2 dependencies.",
    );
    expect(
      summaryText(
        report({ tasks_created: 1, tasks_updated: 0, links_in_file: 0 }),
      ),
    ).toBe("Would create 1 task and update 0.");
  });
  it("one button: preview first, then the import itself", () => {
    expect(actionLabel(null)).toBe("Preview the import");
    expect(actionLabel(report())).toBe("Import 5 tasks");
    expect(actionLabel(report({ tasks_created: 1, tasks_updated: 0 }))).toBe(
      "Import 1 task",
    );
  });
});

describe("what was left out", () => {
  it("is grouped by kind in a fixed order with the key in front of each reason", () => {
    const g = unmappedGroups([
      { what: "link", key: "P-2", reason: "a link was skipped" },
      { what: "column", key: null, reason: "sprint: not imported" },
      { what: "link", key: "P-3", reason: "another" },
      { what: "weird", key: null, reason: "x" },
    ]);
    expect(g.map((x) => x.title)).toEqual([
      "Columns not imported",
      "Links not imported",
      "weird",
    ]);
    expect(g[1]?.reasons).toEqual([
      { about: "P-2", text: "a link was skipped", fromService: true },
      { about: "P-3", text: "another", fromService: true },
    ]);
    expect(unmappedGroups([])).toEqual([]);
  });
  it("has words for every kind of thing the service leaves out (AU-196)", () => {
    const kinds = new Set<string>();
    for (const file of [
      "../project-portfolio-management-service-with-rust/domain/src/mspdi.rs",
      "../project-portfolio-management-service-with-rust/domain/src/tracker_import.rs",
      "../project-portfolio-management-service-with-rust/src/controllers/mspdi_import.rs",
      "../project-portfolio-management-service-with-rust/src/controllers/tracker_import.rs",
    ]) {
      const code = readFileSync(file, "utf8").split("#[cfg(test)]")[0]!;
      const found = [
        ...code.matchAll(/(?:what: |\bnote\(\s*|Unread::\w+,\s*)"([a-z_]+)"/g),
      ].map((m) => m[1]!);
      expect(found.length, file).toBeGreaterThan(0);
      found.forEach((k) => kinds.add(k));
    }
    // One from each way the importers name a kind: a field, a call, and a row of a table.
    for (const what of ["baseline", "resource", "schedule"])
      expect(kinds).toContain(what);
    for (const what of kinds) {
      const title = unmappedGroups([{ what, key: null, reason: "x" }])[0]!
        .title;
      expect(title, what).not.toBe(what);
    }
  });
  it("says in words that the plan's own parents left a parent out (AU-174)", () => {
    const service = readFileSync(
      "../project-portfolio-management-service-with-rust/src/controllers/tracker_import.rs",
      "utf8",
    );
    const reason = /"(with the parents set in the plan[^"]+)"/.exec(
      service,
    )?.[1];
    expect(
      unmappedGroups([{ what: "parent", key: "P-7", reason: reason ?? "" }]),
    ).toEqual([
      {
        title: "Parents not used",
        reasons: [
          {
            about: "P-7",
            text: "the parents set in the plan would put the task under itself, so its parent was left as it was",
            fromService: false,
          },
        ],
      },
    ]);
  });
});

describe("the client", () => {
  it("sends a raw body untouched, with the caller's content type", async () => {
    let seen: RequestInit | undefined;
    const client = new ApiClient({
      baseUrl: "http://x.example",
      fetch: (async (_u: string, init: RequestInit) => {
        seen = init;
        return new Response("{}", {
          status: 200,
          headers: { "content-type": "application/json" },
        });
      }) as unknown as typeof fetch,
    });
    await client.post("/api/x", {
      rawBody: "a,b\n1,2\n",
      headers: { "content-type": "text/csv" },
    });
    expect(seen?.body).toBe("a,b\n1,2\n");
    expect((seen?.headers as Record<string, string>)["content-type"]).toBe(
      "text/csv",
    );
  });
});

import { mspdiReport } from "../../src/lib/api/ppm";
import { batchSummaryText } from "../../src/lib/import-view";
import {
  mspdiHint,
  SOURCE_ACCEPT,
  SOURCE_LABEL,
} from "../../src/lib/import-view";

describe("Microsoft Project", () => {
  it("its report reads like a tracker report, with the task uid as the key", () => {
    const r = mspdiReport({
      dry_run: false,
      tasks_in_file: 3,
      tasks_created: 2,
      tasks_updated: 1,
      links_in_file: 1,
      links_created: 1,
      calendar_imported: true,
      note: "n",
      unmapped: [
        { what: "link", uid: 7, reason: "skipped" },
        { what: "resource", uid: null, reason: "Ann" },
      ],
    });
    expect(r).toMatchObject({
      source: "mspdi",
      dry_run: false,
      items_in_file: 3,
      tasks_created: 2,
      links_created: 1,
    });
    expect(r.unmapped).toEqual([
      { what: "link", key: "task 7", reason: "skipped" },
      { what: "resource", key: null, reason: "Ann" },
    ]);
    expect(r.note).toContain("calendar");
    expect(summaryText(r)).toBe("Created 2 tasks and updated 1; 1 dependency.");
  });
  it("copes with a report that is missing fields", () => {
    expect(mspdiReport({}).unmapped).toEqual([]);
    expect(mspdiReport({}).tasks_created).toBe(0);
  });
  it("offers XML for it, says how to get the XML, and has a label", () => {
    expect(SOURCE_ACCEPT.mspdi).toContain(".xml");
    expect(mspdiHint()).toMatch(/\.mpp/);
    expect(SOURCE_LABEL.mspdi).toMatch(/Microsoft Project/);
  });
});

// AU-11: a preview for a plan that does not exist yet says what the file holds.
describe("batchSummaryText", () => {
  it("counts the file when the service gave no outcome counts", () => {
    const raw = { tasks_in_file: 1, links_in_file: 0 };
    expect(batchSummaryText(raw, mspdiReport(raw))).toBe(
      "In the file: 1 task; 0 dependencies. The plan does not exist yet, so the full report comes with the import.",
    );
  });
  it("keeps the outcome sentence when there are counts", () => {
    const raw = { dry_run: true, tasks_created: 0, tasks_updated: 2 };
    expect(batchSummaryText(raw, mspdiReport(raw))).toBe(
      "Would create 0 tasks and update 2.",
    );
  });
});

describe("the plans an unfinished batch import made (AU-112)", () => {
  const answer = (over: Partial<MspdiBatchAnswer>): MspdiBatchAnswer => ({
    dry_run: false,
    projects: [
      {
        project: "One",
        outcome: "imported",
        plan_pid: "a",
        plan_created: true,
      },
      {
        project: "Two",
        outcome: "imported",
        plan_pid: "b",
        plan_created: false,
      },
      {
        project: "Three",
        outcome: "failed",
        plan_pid: "c",
        plan_created: true,
      },
      { project: "Four", outcome: "not_attempted" },
    ],
    failed_at: 2,
    resource_pool: [],
    cross_project_links: {},
    ...over,
  });
  const one = { pid: "a", name: "One" };
  const three = { pid: "c", name: "Three" };

  it("names the new plans by position, of a failed project too", () => {
    const made = [one, undefined, three, undefined];
    expect(plansMade(answer({}))).toEqual(made);
    expect(
      plansMade(answer({ failed_at: null, job_error: "not finished" })),
    ).toEqual(made);
  });
  it("names none after a preview or a finished import", () => {
    expect(plansMade(answer({ dry_run: true }))).toEqual([]);
    expect(plansMade(answer({ failed_at: null, job_error: null }))).toEqual([]);
  });
  it("knows a mended file by its name and what it says of its project", () => {
    const ns = 'xmlns="http://schemas.microsoft.com/project"';
    const key = (file: string, inside: string) =>
      fileKey({ file, xml: `<Project ${ns}>${inside}</Project>` });
    const one = key("project.xml", "<Name>One</Name>");
    expect(one).not.toBeNull();
    expect(key("project.xml", "<Name>One</Name><Tasks/>")).toBe(one);
    expect(key("project.xml", "<Title>One</Title>")).toBe(one);
    expect(key("project.xml", "<Name>Other</Name>")).not.toBe(one);
    expect(key("copy.xml", "<Name>One</Name>")).not.toBe(one);
    // The file's own name as the project's says nothing, unless something else does.
    expect(key("project.xml", "<Name>Project.mpp</Name>")).toBeNull();
    const dated = (day: string) =>
      key(
        "project.xml",
        `<Name>project.xml</Name><CreationDate>${day}</CreationDate>`,
      );
    expect(dated("2026-01-01")).toBe(dated("2026-01-01"));
    expect(dated("2026-01-01")).not.toBe(dated("2026-01-02"));
    // A calendar's name is not the project's.
    const nested = "<Calendars><Calendar><Name>Standard</Name></Calendar>";
    expect(key("project.xml", `${nested}</Calendars>`)).toBeNull();
    expect(fileKey({ file: "a.xml", xml: "not a project" })).toBeNull();
  });
  it("remembers the plans of an unfinished job until that file finishes", () => {
    const first = rememberMade(new Map(), ["1", "2", "3", "4"], answer({}));
    expect([...first]).toEqual([
      ["1", one],
      ["3", three],
    ]);
    const finished = answer({ failed_at: null });
    // Another file finishing forgets nothing of these.
    expect([...rememberMade(first, ["9"], finished)]).toEqual([...first]);
    expect([...rememberMade(first, ["3"], finished)]).toEqual([["1", one]]);
  });
  it("remembers neither of two files it cannot tell apart", () => {
    expect([
      ...rememberMade(new Map(), ["1", null, "1", null], answer({})),
    ]).toEqual([]);
  });
});
