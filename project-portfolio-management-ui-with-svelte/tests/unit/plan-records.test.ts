import { describe, expect, it } from "vitest";
import type { PpmClient } from "../../src/lib/api/ppm";
import {
  loadPlanRecords,
  recordTitle,
  recordWords,
} from "../../src/lib/plan-records";

describe("plan-records", () => {
  it("loads tasks, risks, milestones and issues with truncation stops", async () => {
    const seenPids: string[] = [];
    const ppm = {
      async listTasks(pid: string) {
        seenPids.push(pid);
        return {
          tasks: [{ pid: "t1", title: "Order servers" }],
          truncated: true,
        };
      },
      async listRisks(pid: string) {
        seenPids.push(pid);
        return [{ pid: "r1", title: "Supply delay" }];
      },
      async milestones(pid: string) {
        seenPids.push(pid);
        return [{ pid: "m1", name: "Go live" }];
      },
      async planIssues(pid: string) {
        seenPids.push(pid);
        return {
          issues: [{ pid: "i1", title: "Cable fault" }],
          more: false,
        };
      },
    } as unknown as PpmClient;

    const records = await loadPlanRecords(ppm, "plan-1");
    expect(seenPids).toEqual(["plan-1", "plan-1", "plan-1", "plan-1"]);
    expect(records.task).toEqual([{ pid: "t1", title: "Order servers" }]);
    expect(records.risk).toEqual([{ pid: "r1", title: "Supply delay" }]);
    expect(records.milestone).toEqual([{ pid: "m1", title: "Go live" }]);
    expect(records.issue).toEqual([{ pid: "i1", title: "Cable fault" }]);
    expect(records.stopAt?.task).toBe(1);
    expect(records.stopAt?.issue).toBeNull();
    expect(records.stopAt?.risk).toBeNull();
    expect(records.stopAt?.milestone).toBeNull();
  });

  it("omits kinds whose endpoint rejects without failing the remaining reads", async () => {
    const ppm = {
      async listTasks() {
        throw new Error("module off");
      },
      async listRisks() {
        return [{ pid: "r1", title: "Supply delay" }];
      },
      async milestones() {
        throw new Error("denied");
      },
      async planIssues() {
        throw new Error("denied");
      },
    } as unknown as PpmClient;

    const records = await loadPlanRecords(ppm, "plan-1");
    expect(records.task).toBeUndefined();
    expect(records.milestone).toBeUndefined();
    expect(records.issue).toBeUndefined();
    expect(records.risk).toEqual([{ pid: "r1", title: "Supply delay" }]);
  });

  it("formats recordWords for known and unknown kinds and resolves recordTitle", () => {
    expect(recordWords("task", "Order servers")).toBe("Task: Order servers");
    expect(recordWords("milestone", "Go live")).toBe("Milestone: Go live");
    expect(recordWords("unknown_kind", "Custom")).toBe("Record: Custom");

    const records = {
      task: [{ pid: "t1", title: "Order servers" }],
    };
    expect(recordTitle(records, "task", "t1")).toBe("Order servers");
    expect(recordTitle(records, "task", "missing")).toBeNull();
    expect(recordTitle(records, "risk", "r1")).toBeNull();
    expect(recordTitle(records, "unknown_kind", "t1")).toBeNull();
  });
});
