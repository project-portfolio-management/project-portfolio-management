// AU-183: a list the service cuts says where it stops.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { CUT_AT, issuesStopAt, stopsAt, tasksStopAt } from "#lib/list-stops.js";
import { loadPlanRecords } from "#lib/plan-records.js";
import type { PpmClient } from "#lib/api/ppm.js";
import { read, svelteFiles } from "./svelte-ast";

const SERVICE = "../project-portfolio-management-service-with-rust/src";
const service = (file: string) => readFileSync(`${SERVICE}/${file}`, "utf8");

describe("a list the service cuts", () => {
  it("stops only when it is as long as the cut", () => {
    const rows = (n: number) => Array.from({ length: n }, () => ({}));
    expect(stopsAt(rows(199), 200)).toBeNull();
    expect(stopsAt(rows(200), 200)).toBe(200);
    expect(stopsAt(null, 200)).toBeNull();
    expect(tasksStopAt({ tasks: rows(3) })).toBeNull();
    expect(tasksStopAt({ tasks: rows(3), truncated: false })).toBeNull();
    expect(tasksStopAt({ tasks: rows(3), truncated: true })).toBe(3);
    expect(issuesStopAt({ issues: rows(3) })).toBeNull();
    expect(issuesStopAt({ issues: rows(3), truncated: true })).toBe(3);
  });

  it("is cut where the service cuts it", () => {
    // The service names each limit once, reads one row more, and cuts there (AU-132).
    for (const [file, name, at] of [
      ["strategy", "IDEAS_LISTED", CUT_AT.ideas],
      ["bulk", "JOBS_LISTED", CUT_AT.jobs],
      ["bulk", "QUEUE_LISTED", CUT_AT.held],
      ["approvals", "LISTED", CUT_AT.approvals],
      ["governance", "PROPOSALS_LISTED", CUT_AT.proposals],
    ] as const) {
      const source = service(`controllers/${file}.rs`);
      expect(source).toContain(`\nconst ${name}: usize = ${at};`);
      expect(source).toContain(`super::cut(&mut rows, ${name})`);
    }
    expect(service("controllers/email_deliveries.rs")).toContain(
      `"limit", (1, ${CUT_AT.emails})`,
    );
    expect(service("controllers/mod.rs")).toContain(
      `pub const MAX_LIMIT: u64 = ${CUT_AT.plain};`,
    );
    expect(service("controllers/paging.rs")).toContain(
      "page_with(&key.0, &uri, MAX_LIMIT, MAX_LIMIT)",
    );
    expect(service("controllers/issues.rs")).toContain(
      '"truncated": truncated,',
    );
  });

  it("each kind of a plan's records says where it stops", async () => {
    const rows = (n: number) =>
      Array.from({ length: n }, (_, i) => ({ pid: `${i}`, title: "x" }));
    const client = (cut: boolean) =>
      ({
        listTasks: async () => ({ tasks: rows(2), truncated: cut }),
        listRisks: async () => rows(cut ? 500 : 499),
        milestones: async () => rows(cut ? 500 : 0),
        planIssues: async () => ({ issues: rows(3), truncated: cut }),
      }) as unknown as PpmClient;
    expect((await loadPlanRecords(client(true), "p")).stopAt).toEqual({
      task: 2,
      risk: 500,
      milestone: 500,
      issue: 3,
    });
    expect((await loadPlanRecords(client(false), "p")).stopAt).toEqual({
      task: null,
      risk: null,
      milestone: null,
      issue: null,
    });
  });

  it("no component reads the proposals without saying that the list was cut", () => {
    const silent = svelteFiles().filter((file) => {
      const { source } = read(file);
      return (
        /\blistProposals\(/.test(source) &&
        !/\bCUT_AT\.proposals\b/.test(source)
      );
    });
    expect(silent).toEqual([]);
  });

  it("no component offers a plan's tasks without saying that the list was cut", () => {
    const silent = svelteFiles().filter((file) => {
      const { source } = read(file);
      return (
        /\b(?:listTasks|loadPlanRecords)\(/.test(source) &&
        !/\btasksStopAt\(|\.truncated\b|<(?:RecordPicker|StatusUpdateForm)\b/.test(
          source,
        )
      );
    });
    expect(silent).toEqual([]);
  });

  it("the two choosers of a plan's records say it for each kind", () => {
    for (const name of ["RecordPicker", "StatusUpdateForm"])
      expect(
        readFileSync(`src/lib/components/${name}.svelte`, "utf8"),
      ).toContain("<ListStops at={records.stopAt?.[k]} ");
  });

  it("no component shows a plan's risks, milestones or issues without the note", () => {
    const silent = svelteFiles().filter((file) => {
      const { source } = read(file);
      return (
        /\b(?:listRisks|milestones|planIssues|loadPlanRecords)\(/.test(
          source,
        ) && !/<(?:ListStops|RecordPicker|StatusUpdateForm)\b/.test(source)
      );
    });
    expect(silent).toEqual([]);
  });
});
