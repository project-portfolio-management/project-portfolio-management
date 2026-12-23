// AU-145: "today" is the deployment's day where the service checks a date by it, and never the day in UTC written by hand.
import { describe, expect, it } from "vitest";
import { deploymentToday } from "#lib/deployment-day.js";
import { lineOf, read, svelteFiles } from "./svelte-ast";

const LATE = () => new Date("2026-12-31T23:30:00Z");

describe("the deployment's day", () => {
  it("is the day the service gives, not the one in UTC", async () => {
    const service = { todayTimeZone: async () => ({ today: "2027-01-01" }) };
    expect(await deploymentToday(service, LATE)).toBe("2027-01-01");
  });

  it("is the day in UTC when the service does not say", async () => {
    const fails = { todayTimeZone: () => Promise.reject(new Error("503")) };
    expect(await deploymentToday(fails, LATE)).toBe("2026-12-31");
    const odd = { todayTimeZone: async () => ({}) as { today: string } };
    expect(await deploymentToday(odd, LATE)).toBe("2026-12-31");
  });

  it("no component works out today in UTC by itself", () => {
    const found = svelteFiles().flatMap((file) => {
      const { source } = read(file);
      return [
        ...source.matchAll(
          /new Date\(\s*(?:Date\.now\(\)\s*)?\)\s*\.toISOString\(\)\s*\.(?:slice|substring|split)\(/g,
        ),
      ].map((m) => `${file}:${lineOf(source, m.index)}`);
    });
    expect(found).toEqual([]);
  });
});
