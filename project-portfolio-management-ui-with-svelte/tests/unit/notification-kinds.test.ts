// Every kind of notification has words on /me/notifications (AU-199): those the service writes, read from its calls that write one, and
// those a person can switch off, read from the service's list. A new kind without words fails here, and so does a call whose kind is
// neither text nor a constant of its file, and a second place that writes the table. Not covered: a call under another name.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { enumLabel } from "../../src/lib/enum-labels";

const SERVICE = "../project-portfolio-management-service-with-rust/src";
const PREFERENCES = readFileSync(
  join(
    process.cwd(),
    "../project-portfolio-management-service-with-rust/domain/src/notification_prefs.rs",
  ),
  "utf8",
);
const FILES = readdirSync(join(process.cwd(), SERVICE), {
  recursive: true,
  encoding: "utf8",
}).filter((name) => name.endsWith(".rs"));

/** The arguments of the call whose opening bracket is just before `start`. */
function argumentsAt(source: string, start: number, name: string): string[] {
  const args = [""];
  let depth = 0;
  for (let i = start; i < source.length; i++) {
    const c = source[i]!;
    if (c === '"') {
      const text = /^"(?:[^"\\]|\\.)*"/s.exec(source.slice(i))?.[0];
      if (!text) throw new Error(`${name}: a call this test cannot read`);
      args[args.length - 1] += text;
      i += text.length - 1;
      continue;
    }
    if (")]}".includes(c) && depth-- === 0) break;
    if ("([{".includes(c)) depth++;
    if (c === "," && depth === 0) args.push("");
    else args[args.length - 1] += c;
  }
  return args.map((a) => a.trim());
}

/**
 * Each call that writes a notification, outside the function that all of them use: its file, and its kind in quotes (a constant of
 * the same file is looked up).
 */
const SOURCES = FILES.map((name) => ({
  name,
  // Without the lines that are only a comment, and the comments at the end of a line of code.
  source: readFileSync(join(process.cwd(), SERVICE, name), "utf8").replace(
    /^\s*\/\/.*$|(?<=[,;({]\s*)\/\/.*$/gm,
    "",
  ),
}));
const CALLS = SOURCES.flatMap(({ name, source }) => {
  const text = (kind: string) =>
    /^[A-Z_]+$/.test(kind)
      ? (new RegExp(`const ${kind}: &str = ("[^"]+");`).exec(source)?.[1] ??
        kind)
      : kind;
  return [...source.matchAll(/(?<!fn )\b(?:notify_on|notify_whole)\s*\(/g)].map(
    (m) => ({
      name,
      kind: text(argumentsAt(source, m.index + m[0].length, name)[4] ?? ""),
    }),
  );
});

const count = (text: RegExp) =>
  SOURCES.reduce((n, { source }) => n + [...source.matchAll(text)].length, 0);

describe("the kinds of notification", () => {
  it("can be read where the service writes one", () => {
    expect(CALLS.length).toBeGreaterThan(10);
    for (const { name, kind } of CALLS)
      expect(kind, name).toMatch(/^"[a-z_]+"$/);
  });
  it("are written in one place, which two functions use", () => {
    expect(count(/INSERT INTO notifications\b/g)).toBe(1);
    // The function itself, and its calls in notify_on and notify_whole.
    expect(count(/\bwrite_notification\(/g)).toBe(3);
  });
  it("all have words", () => {
    const list = /pub const KINDS: [^=]*= &?\[([^\]]*)\]/.exec(
      PREFERENCES,
    )?.[1];
    const known = [...(list ?? "").matchAll(/"([a-z_]+)"/g)].map((m) => m[1]!);
    expect(known).toContain("auto_watch");
    const kinds = new Set([...known, ...CALLS.map((c) => c.kind.slice(1, -1))]);
    for (const kind of kinds)
      expect(enumLabel("notify_kind", kind), kind).not.toBe(kind);
  });
});
