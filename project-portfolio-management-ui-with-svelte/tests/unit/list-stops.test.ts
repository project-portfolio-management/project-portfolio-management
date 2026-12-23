// AU-183: a list the service cuts says where it stops.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { CUT_AT, stopsAt, tasksStopAt } from "#lib/list-stops.js";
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
  });

  it("is cut where the service cuts it", () => {
    expect(service("controllers/strategy.rs")).toContain(
      `.take(${CUT_AT.ideas})`,
    );
    const bulk = service("controllers/bulk.rs");
    expect(bulk).toContain(`ORDER BY id DESC LIMIT ${CUT_AT.jobs}"`);
    expect(bulk).toContain(`ORDER BY id LIMIT ${CUT_AT.held}"`);
    expect(service("controllers/approvals.rs")).toContain(
      `ORDER BY id DESC LIMIT ${CUT_AT.approvals}"`,
    );
    expect(service("controllers/email_deliveries.rs")).toContain(
      `"limit", (1, ${CUT_AT.emails})`,
    );
  });

  it("no component offers a plan's tasks without saying that the list was cut", () => {
    const silent = svelteFiles().filter((file) => {
      const { source } = read(file);
      return (
        /\b(?:listTasks|loadPlanRecords)\(/.test(source) &&
        !/\btasksStopAt\(|\.truncated\b|<RecordPicker\b/.test(source)
      );
    });
    expect(silent).toEqual([]);
  });
});
