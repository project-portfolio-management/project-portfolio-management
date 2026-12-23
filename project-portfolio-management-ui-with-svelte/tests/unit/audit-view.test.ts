// AU-145: every action the service writes to its audit trail has words. The names are read from the service's source, so a
// new one fails here until it is given words. What this does not see: a name held in a variable where it is written.
import { describe, expect, it } from "vitest";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { actionChoices, actionWords, KNOWN_ACTIONS } from "#lib/audit-view.js";
import { i18n } from "#lib/i18n.svelte.js";

const SERVICE = join(
  process.cwd(),
  "../project-portfolio-management-service-with-rust/src",
);
const rust = (dir: string): string[] =>
  readdirSync(dir).flatMap((name) => {
    const full = join(dir, name);
    if (statSync(full).isDirectory()) return rust(full);
    return name.endsWith(".rs") ? [full] : [];
  });

/** The third argument of every call that writes an audit row: the action. */
function actionArguments(source: string): string[] {
  const out: string[] = [];
  for (const m of source.matchAll(
    /(?:\brecord_on|\brecord_or_log_on|(?<!fn )\baudit)\(/g,
  )) {
    const args: string[] = [];
    let depth = 1;
    let quoted = false;
    let from = m.index + m[0].length;
    for (let i = from; i < source.length && depth > 0; i++) {
      const c = source[i]!;
      if (quoted) {
        if (c === "\\") i++;
        else if (c === '"') quoted = false;
      } else if (c === '"') quoted = true;
      else if ("([{".includes(c)) depth++;
      else if (")]}".includes(c)) depth--;
      if (!quoted && ((c === "," && depth === 1) || depth === 0)) {
        args.push(source.slice(from, i));
        from = i + 1;
      }
    }
    if (args[2]) out.push(args[2]);
  }
  return out;
}

describe("the words of the audit trail", () => {
  const written = rust(SERVICE)
    .flatMap((f) => actionArguments(readFileSync(f, "utf8")))
    .flatMap((a) =>
      [
        // Not what it is compared with: `if b.action == "sign"`.
        ...a.replace(/== *"[^"]*"/g, "").matchAll(/"([a-z_{}]+)"/g),
      ].map((m) => m[1]!),
    );

  it("cover every action the service writes out by name", () => {
    expect(written.length).toBeGreaterThan(300);
    const codes = [...KNOWN_ACTIONS];
    const missing = written.filter((name) => {
      // `approval_{status}`: at least one with the same beginning and end.
      const [start, end] = name.split(/\{[a-z_]*\}/);
      return end === undefined
        ? !codes.includes(name)
        : !codes.some((c) => c.startsWith(start!) && c.endsWith(end));
    });
    expect([...new Set(missing)]).toEqual([]);
  });

  it("differ from one action to the next, in every language", () => {
    for (const locale of i18n.locales) {
      i18n.set(locale);
      const words = [...KNOWN_ACTIONS].map((c) => actionWords(c));
      expect(words).not.toContain(null);
      expect(words.filter((w, i) => words.indexOf(w) !== i)).toEqual([]);
    }
    i18n.set("en-001");
  });

  it("say what the action is about and what happened", () => {
    expect(actionWords("task_moved_plan")).toBe("Task: moved to another plan");
    expect(actionWords("created")).toBe("Plan: created");
    expect(actionWords("a_later_action")).toBeNull();
    expect(actionWords("constructor")).toBeNull();
  });

  it("offer every action, and those in the rows that this version does not know", () => {
    const choices = actionChoices(["created", "a_later_action"]);
    expect(choices.map((c) => c.code)).toContain("a_later_action");
    expect(choices).toHaveLength(KNOWN_ACTIONS.size + 1);
    // The one that is chosen stays among them when no row holds it.
    expect(
      actionChoices(["created"], "a_later_action").map((c) => c.code),
    ).toContain("a_later_action");
    expect(actionChoices([], "")).toHaveLength(KNOWN_ACTIONS.size);
    const words = choices.map((c) => c.words);
    expect(words.indexOf("Plan: created")).toBeLessThan(
      words.indexOf("Task: created"),
    );
  });
});
