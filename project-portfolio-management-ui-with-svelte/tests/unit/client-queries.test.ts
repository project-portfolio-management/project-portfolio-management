// AU-209: every request the API client makes is one the service documents, its query included. `client-routes` and
// `client-bodies` read the client's source; this calls each method of each client with arguments made from its types, and
// compares the request that leaves with the service's `openapi.json`, whose query parameters come from the types the
// handlers read. The service passes over a name it does not know, so a misspelt one is no error there: the reader gets the
// answer to another question. Then it changes one argument at a time: the request must change, and in the query or the
// body only under the argument's name. A text holds a space and an `&`, so one that is not encoded shows.
//
// Not seen here: a method that calls another documented route than its name says; two words of a list, or two numbers,
// that changed places in a path; an id (a name that ends in "pid") that is not encoded; an argument left out because it is
// 0 or empty; a header or a body that is always the same; what a method makes of the answer; a word the service does not
// take, where the document does not list the words; and an address a page puts together without these clients.

import { beforeAll, describe, it, expect } from "vitest";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import ts from "typescript";
import { CapabilityClient } from "#lib/api/capabilities.js";
import { ApiClient } from "#lib/api/client.js";
import { PlanRepository } from "#lib/api/plans.js";
import { PpmClient } from "#lib/api/ppm.js";
import { TbaClient } from "#lib/api/tba.js";

const ROOT = process.cwd();
const CLIENTS = [
  { file: "ppm.ts", make: (h: ApiClient) => new PpmClient(h) },
  { file: "plans.ts", make: (h: ApiClient) => new PlanRepository(h) },
  { file: "capabilities.ts", make: (h: ApiClient) => new CapabilityClient(h) },
  { file: "tba.ts", make: (h: ApiClient) => new TbaClient(h) },
];

type Parameter = {
  name: string;
  in: string;
  required?: boolean;
  schema?: { type?: string; enum?: string[] };
};
type Operation = { parameters?: Parameter[] };
const PATHS: Record<string, Record<string, Operation>> = JSON.parse(
  readFileSync(
    join(
      ROOT,
      "../project-portfolio-management-service-with-rust/openapi.json",
    ),
    "utf8",
  ),
).paths;

const PID = "00000000-0000-4000-8000-";
const SERVICE = "http://service";
/** Arguments that another one, also given, replaces: `method.argument`. */
const REPLACED = new Set<string>([
  // The address of the next page holds both ids.
  "riskScores.pid",
  "riskScores.riskPid",
  // The limits themselves, or how many to spread.
  "scenarioFrontier.steps",
]);
/** Arguments sent under a name that is not their own: `method.argument`, and that name. */
const RENAMED: Record<string, string> = {
  "attachments.kind": "subject_kind",
  "burndown.sprintPid": "sprint",
  "comments.kind": "subject_kind",
  "list.parentRef": "parent",
  "listPage.parentRef": "parent",
  "mapCostCode.linePid": "budget_line_pid",
  "reactions.kind": "subject_kind",
  "references.recordPid": "pid",
  "riskScores.older": "cursor",
  "setLineAllocation.allocationPid": "funding_allocation_pid",
  "setLineFundingSource.sourcePid": "funding_source_pid",
  "uploadAttachment.kind": "subject_kind",
  "watchStatus.kind": "subject_kind",
};
/** An id that stands before an earlier argument's in the path, on purpose: `method.argument`. */
const OUT_OF_ORDER = new Set(["removePlanLink.taskPid"]);
/** A text that is no text: the address of the next page, as the service's `Link` header gives it. */
const NAMED: Record<string, string> = {
  older: "/api/plans/p/risks/r/scores?cursor=x",
};

/** The operation a request is for: a written-out segment is preferred to a parameter. */
function operationFor(
  method: string,
  path: string,
): { template: string; operation: Operation } | null {
  const want = path.split("/");
  const fits = Object.keys(PATHS)
    .filter((template) => PATHS[template]?.[method])
    .map((template) => ({ template, segments: template.split("/") }))
    .filter(
      ({ segments }) =>
        segments.length === want.length &&
        segments.every((s, i) => (s.startsWith("{") ? want[i] : s === want[i])),
    )
    .sort(
      (a, b) =>
        a.segments.filter((s) => s.startsWith("{")).length -
        b.segments.filter((s) => s.startsWith("{")).length,
    );
  const best = fits[0];
  const operation = best && PATHS[best.template]?.[method];
  return operation ? { template: best.template, operation } : null;
}

/** The headers a client method may set. */
const HEADERS = ["accept", "content-type", "idempotency-key", "if-match"];

/** What is wrong with a request, against the document. */
function faults({ method, url, headers }: Sent): string[] {
  const [path = "", search = ""] = url.split("?");
  const found = operationFor(method, path);
  if (!found) return ["no such route"];
  const { template, operation } = found;
  const known = new Map(
    (operation.parameters ?? [])
      .filter((p) => p.in === "query")
      .map((p) => [p.name, p]),
  );
  const sent = new URLSearchParams(search);
  const out: string[] = [];
  const parts = path.split("/");
  template.split("/").forEach((segment, i) => {
    const part = parts[i] ?? "";
    if (/[ &]/.test(part)) out.push(`does not encode ${segment}`);
    const schema = (operation.parameters ?? []).find(
      (p) => p.in === "path" && segment === `{${p.name}}`,
    )?.schema;
    if (schema?.type === "integer" && !/^\d+$/.test(part))
      out.push(`has ${part} for ${segment}`);
  });
  for (const name of Object.keys(JSON.parse(headers || "{}")))
    if (!HEADERS.includes(name.toLowerCase()))
      out.push(`sets the header ${name}`);
  for (const [name, value] of sent) {
    const schema = known.get(name)?.schema;
    if (!known.has(name)) out.push(`sends ${name}`);
    else if (schema?.enum && !schema.enum.includes(value))
      out.push(`sends ${name}=${value}`);
    else if (
      (schema?.type === "integer" && !/^-?\d+$/.test(value)) ||
      (schema?.type === "number" && !Number.isFinite(Number(value))) ||
      (schema?.type === "boolean" && !["true", "false"].includes(value))
    )
      out.push(`sends ${name}=${value}, not ${schema.type}`);
  }
  for (const p of known.values())
    if (p.required && !sent.has(p.name)) out.push(`leaves out ${p.name}`);
  return out;
}

/** One text, number, yes or no, or word of a list in the arguments: where it is, and another value for it. */
type Leaf = {
  path: (string | number)[];
  name: string;
  value: unknown;
  other: unknown;
};

/** Makes a value of a type. `turn` chooses the member of a union, so that each is used in one of the calls. */
class Maker {
  /** The most members of any union met, which is how many calls show them all. */
  widest = 1;
  readonly leaves: Leaf[] = [];
  constructor(
    private readonly checker: ts.TypeChecker,
    private readonly turn: number,
  ) {}

  /** A value nothing else has: `start`, and twelve digits. */
  private unique(start: string): string {
    return `${start}${700_000_000_001 + this.leaves.length}`;
  }

  private leaf<T>(
    path: Leaf["path"],
    name: string,
    value: T,
    other: unknown,
  ): T {
    this.leaves.push({ path, name, value, other });
    return value;
  }

  make(
    type: ts.Type,
    name: string,
    at: ts.Node,
    path: Leaf["path"],
    others: unknown[] = [],
  ): unknown {
    const has = (flag: ts.TypeFlags) => (type.flags & flag) !== 0;
    if (type.isUnion() && !has(ts.TypeFlags.Boolean)) {
      const members = type.types.filter(
        (t) =>
          !(
            t.flags &
            (ts.TypeFlags.Undefined |
              ts.TypeFlags.Null |
              ts.TypeFlags.BooleanLiteral)
          ),
      );
      if (members.length === 0) return this.leaf(path, name, true, false);
      this.widest = Math.max(this.widest, members.length);
      const member = members[this.turn % members.length] as ts.Type;
      const next = members[(this.turn + 1) % members.length] as ts.Type;
      // The next word of the list, or none where it is the only one and may be left out.
      const words =
        next !== member && next.isStringLiteral()
          ? [next.value]
          : type.types.some((t) => t.flags & ts.TypeFlags.Undefined)
            ? [undefined]
            : [];
      return this.make(member, name, at, path, words);
    }
    if (type.isStringLiteral() || type.isNumberLiteral())
      return others.length > 0
        ? this.leaf(path, name, type.value, others[0])
        : type.value;
    if (has(ts.TypeFlags.BooleanLike))
      return this.leaf(path, name, true, false);
    if (has(ts.TypeFlags.NumberLike))
      return this.leaf(path, name, Number(this.unique("")), 5);
    if (has(ts.TypeFlags.StringLike)) {
      const address = NAMED[name];
      return address
        ? this.leaf(path, name, address, `${address}y`)
        : this.leaf(
            path,
            name,
            this.unique(/pid$/i.test(name) ? PID : "a b&"),
            "other",
          );
    }
    if (has(ts.TypeFlags.Unknown | ts.TypeFlags.Any))
      return this.leaf(path, name, this.unique("any "), "other");
    if (!has(ts.TypeFlags.Object | ts.TypeFlags.Intersection)) return undefined;
    const symbol = type.getSymbol()?.name;
    if (symbol === "File" || symbol === "Blob")
      return this.leaf(path, name, new Blob(["x"]), new Blob(["other"]));
    if (symbol === "ArrayBuffer" || symbol === "Uint8Array")
      return new Uint8Array([1]);
    if (type.getCallSignatures().length > 0) return () => undefined;
    if (this.checker.isArrayLikeType(type)) {
      const item = this.checker.getIndexTypeOfType(type, ts.IndexKind.Number);
      return item && path.length < 6
        ? [this.make(item, name, at, [...path, 0])]
        : [];
    }
    if (path.length >= 6) return {};
    // A record of anything: one field of it.
    const field = type.getStringIndexType();
    if (field && type.getProperties().length === 0)
      return { a_field: this.make(field, "a_field", at, [...path, "a_field"]) };
    return Object.fromEntries(
      type
        .getProperties()
        .map((p) => [
          p.name,
          this.make(this.checker.getTypeOfSymbolAtLocation(p, at), p.name, at, [
            ...path,
            p.name,
          ]),
        ]),
    );
  }
}

/** `value` with `other` at `path`; the rest is shared. */
function replaced(value: unknown, path: Leaf["path"], other: unknown): unknown {
  const [step, ...rest] = path;
  if (step === undefined) return other;
  const inner = (value as Record<string | number, unknown>)[step];
  const next = replaced(inner, rest, other);
  if (Array.isArray(value)) return value.map((v, i) => (i === step ? next : v));
  return { ...(value as object), [step]: next };
}

const snake = (name: string) =>
  name.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);

type Sent = { method: string; url: string; body: string; headers: string };

/** Where two requests differ: `?name` in the query, `/3` for a part of the path, `body.name`, or `headers`. */
function differences(a: Sent, b: Sent): string[] {
  const out: string[] = [];
  const [pathA = "", queryA] = a.url.split("?");
  const [pathB = "", queryB] = b.url.split("?");
  const partsB = pathB.split("/");
  pathA.split("/").forEach((part, i) => {
    if (part !== partsB[i]) out.push(`/${i}`);
  });
  const [inA, inB] = [new URLSearchParams(queryA), new URLSearchParams(queryB)];
  for (const name of new Set([...inA.keys(), ...inB.keys()]))
    if (inA.get(name) !== inB.get(name)) out.push(`?${name}`);
  const walk = (x: unknown, y: unknown, name: string) => {
    if (JSON.stringify(x) === JSON.stringify(y)) return;
    if (typeof x !== "object" || typeof y !== "object" || !x || !y) {
      out.push(`body.${name}`);
      return;
    }
    for (const key of new Set([...Object.keys(x), ...Object.keys(y)]))
      walk(
        (x as Record<string, unknown>)[key],
        (y as Record<string, unknown>)[key],
        Array.isArray(x) ? name : key,
      );
  };
  const read = (body: string): unknown => {
    try {
      return JSON.parse(body);
    } catch {
      return body;
    }
  };
  walk(read(a.body), read(b.body), "");
  if (a.headers !== b.headers) out.push("headers");
  return out;
}

/** The methods a client file declares, with their parameters. */
function methodsOf(program: ts.Program, file: string): ts.MethodDeclaration[] {
  const source = program.getSourceFile(join(ROOT, "src/lib/api", file));
  return (source?.statements ?? [])
    .filter(ts.isClassDeclaration)
    .flatMap((c) => c.members.filter(ts.isMethodDeclaration))
    .filter(
      (m) =>
        !m.modifiers?.some(
          (x) =>
            x.kind === ts.SyntaxKind.StaticKeyword ||
            x.kind === ts.SyntaxKind.PrivateKeyword,
        ),
    );
}

const wrong = new Set<string>();
const silent: string[] = [];
const excused = new Set<string>();
let methods = 0;
let queries = 0;
let changed = 0;

/** Calls one method and gives the requests that leave. */
async function requestsOf(
  make: (http: ApiClient) => unknown,
  name: string,
  args: unknown[],
): Promise<Sent[]> {
  const sent: Sent[] = [];
  const http = new ApiClient({
    baseUrl: SERVICE,
    fetch: async (url, init) => {
      const headers = { ...(init?.headers as Record<string, string>) };
      // One the client made up itself is another each time.
      if (/^[0-9a-f-]{36}$/.test(headers["idempotency-key"] ?? ""))
        delete headers["idempotency-key"];
      const body = init?.body;
      sent.push({
        method: (init?.method ?? "GET").toLowerCase(),
        url: String(url).slice(SERVICE.length),
        body: body instanceof Blob ? `file of ${body.size}` : String(body),
        headers: JSON.stringify(headers),
      });
      return new Response("{}", {
        headers: { "content-type": "application/json" },
      });
    },
  });
  const client = make(http) as Record<string, (...args: unknown[]) => unknown>;
  // What a method makes of an empty answer is not the question here.
  const result = await Promise.resolve()
    .then(() => client[name]?.(...args))
    .catch(() => undefined);
  // An address for a link, through this app's own proxy.
  const link =
    typeof result === "string" && /\/api\/proxy(\/.*)$/.exec(result)?.[1];
  if (link) sent.push({ method: "get", url: link, body: "", headers: "" });
  return sent;
}

beforeAll(async () => {
  const program = ts.createProgram(
    CLIENTS.map((c) => join(ROOT, "src/lib/api", c.file)),
    {
      target: ts.ScriptTarget.ES2022,
      module: ts.ModuleKind.ESNext,
      moduleResolution: ts.ModuleResolutionKind.Bundler,
      strict: true,
      noEmit: true,
      skipLibCheck: true,
      paths: { "#lib/*": [join(ROOT, "src/lib/*")] },
      lib: ["lib.es2022.d.ts", "lib.dom.d.ts"],
    },
  );
  const checker = program.getTypeChecker();
  for (const { file, make } of CLIENTS)
    for (const method of methodsOf(program, file)) {
      methods += 1;
      const name = method.name.getText();
      const at = `${file} ${name}`;
      const call = async (args: unknown[]) => {
        const sent = await requestsOf(make, name, args);
        if (sent.length === 0) silent.push(at);
        for (const r of sent) {
          if (r.url.includes("?")) queries += 1;
          for (const fault of faults(r))
            wrong.add(`${at}: ${r.method} ${r.url} ${fault}`);
        }
        return sent;
      };
      const needed = method.parameters.filter(
        (p) => !p.questionToken && !p.initializer,
      ).length;
      let turns = 1;
      for (let turn = 0; turn < turns; turn++) {
        const maker = new Maker(checker, turn);
        const args = method.parameters.map((p, i) =>
          maker.make(checker.getTypeAtLocation(p), p.name.getText(), p, [i]),
        );
        turns = maker.widest;
        const base = await call(args);
        if (turn === 0) await call(args.slice(0, needed));
        // Each argument by itself: another value for it is seen in the request, where its name belongs.
        let last = 0;
        for (const leaf of maker.leaves) {
          const other = await requestsOf(
            make,
            name,
            replaced(args, leaf.path, leaf.other) as unknown[],
          );
          changed += 1;
          const key = `${name}.${leaf.name}`;
          const seen = base.flatMap((r, i) =>
            other[i]
              ? differences(r, other[i])
              : ["another number of requests"],
          );
          if (seen.length === 0) {
            if (REPLACED.has(key)) excused.add(key);
            else wrong.add(`${at}: ${leaf.name} is not sent`);
          }
          for (const place of seen) {
            const part = /^\/(\d+)$/.exec(place)?.[1];
            if (part) {
              // The ids in a path stand in the order of the arguments.
              if (leaf.other !== "other") continue;
              if (Number(part) < last) {
                if (OUT_OF_ORDER.has(key)) excused.add(key);
                else wrong.add(`${at}: ${leaf.name} is out of its place`);
              }
              last = Number(part);
            } else if (/^(\?|body\.)./.test(place)) {
              const under = place.replace(/^(\?|body\.)/, "");
              if (
                place.startsWith("?") &&
                !NAMED[leaf.name] &&
                !base.some(
                  (r) =>
                    new URLSearchParams(r.url.split("?")[1]).get(under) ===
                    String(leaf.value),
                )
              )
                wrong.add(`${at}: ${leaf.name} is sent with another value`);
              if (under === leaf.name || under === snake(leaf.name)) continue;
              if (RENAMED[key] === under) excused.add(key);
              else wrong.add(`${at}: ${leaf.name} is sent as ${under}`);
            }
          }
        }
      }
    }
}, 120_000);

describe("the requests of the API client (AU-209)", () => {
  it("are all made", () => {
    expect([...new Set(silent)]).toEqual([]);
    expect(methods).toBeGreaterThan(600);
    expect(queries).toBeGreaterThan(150);
    expect(changed).toBeGreaterThan(1500);
  });

  it("are for routes, names and values that the service documents, and hold every argument", () => {
    expect([...wrong]).toEqual([]);
  });

  it("have no exception that nothing needs", () => {
    expect(
      [...REPLACED, ...OUT_OF_ORDER, ...Object.keys(RENAMED)].sort(),
    ).toEqual([...excused].sort());
  });
});
