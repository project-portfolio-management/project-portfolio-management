// RG-12: the shared session store. The RESP client is tested against a fake server that speaks the
// subset it needs; the Redis store against that fake; and, when REDIS_TEST_URL is set (CI sets it),
// the same checks against a real Redis.

import net from "node:net";
import { describe, expect, it, vi } from "vitest";
import {
  RedisClient,
  RespParser,
  encodeCommand,
} from "../../src/lib/server/resp";
import {
  MemorySessionStore,
  RedisSessionStore,
  SCRIPT,
  type SessionStore,
} from "../../src/lib/server/session-store";
import {
  OidcStore,
  REFRESH_LOCK_MS,
  accessTokenFor,
} from "../../src/lib/server/oidc-session";
import { randomToken } from "../../src/lib/server/oidc";
import { runScript } from "./redis-scripts";

const claims = {
  iss: "i",
  sub: "s",
  aud: "a",
  exp: 9e9,
  name: "Ada",
  roles: ["Portfolio.Editor"],
} as never;

describe("RESP", () => {
  it("encodes a command as bulk strings, counting bytes not characters", () => {
    expect(encodeCommand(["SET", "k", "é"]).toString()).toBe(
      "*3\r\n$3\r\nSET\r\n$1\r\nk\r\n$2\r\né\r\n",
    );
  });

  it("parses every reply type, across arbitrary chunk boundaries", () => {
    const wire = Buffer.from(
      "+OK\r\n:42\r\n$5\r\nhello\r\n$-1\r\n*2\r\n$1\r\na\r\n:7\r\n-ERR boom\r\n",
    );
    for (const cut of [1, 3, 7, 11, wire.length - 2]) {
      const p = new RespParser();
      const out = [
        ...p.feed(wire.subarray(0, cut)),
        ...p.feed(wire.subarray(cut)),
      ];
      expect(out.slice(0, 5)).toEqual(["OK", 42, "hello", null, ["a", 7]]);
      expect(out[5]).toBeInstanceOf(Error);
      expect((out[5] as Error).message).toBe("ERR boom");
    }
  });

  it("refuses an unknown reply type instead of guessing", () => {
    expect(() => new RespParser().feed(Buffer.from("?x\r\n"))).toThrow();
  });

  it("refuses absurd lengths instead of waiting for them", () => {
    expect(() =>
      new RespParser().feed(Buffer.from("$99999999999\r\n")),
    ).toThrow();
    expect(() =>
      new RespParser().feed(Buffer.from("*99999999999\r\n")),
    ).toThrow();
    expect(() => new RespParser().feed(Buffer.from("$abc\r\n"))).toThrow();
  });

  it("never loops or crashes on random bytes: it answers or throws", () => {
    let x = 123456789;
    const rnd = () => (x = (x * 1103515245 + 12345) & 0x7fffffff) >>> 0;
    const starts = ["+", "-", ":", "$", "*", "?", ""];
    for (let i = 0; i < 3000; i++) {
      const len = rnd() % 60;
      const body = Buffer.from(Array.from({ length: len }, () => rnd() % 256));
      const wire = Buffer.concat([
        Buffer.from(starts[rnd() % starts.length]!),
        body,
      ]);
      const p = new RespParser();
      try {
        p.feed(wire);
        p.feed(Buffer.from("\r\n"));
      } catch {
        // refusing is fine
      }
    }
  });

  it("refuses a URL that is not redis:// or rediss://", () => {
    expect(() => new RedisClient({ url: "http://x" })).toThrow();
  });
});

/** A fake Redis: GET, SET (EX/XX/KEEPTTL), EVAL of the store's own scripts, GETDEL, DEL, AUTH, SELECT, with a clock the test moves. */
async function fakeRedis(requirePassword?: string) {
  const data = new Map<string, { v: string; exp: number | null }>();
  const clock = { now: 1_000_000 };
  const log: string[][] = [];
  const server = net.createServer((sock) => {
    let authed = !requirePassword;
    let buf = Buffer.alloc(0);
    sock.on("data", (chunk) => {
      buf = Buffer.concat([buf, chunk]);
      for (;;) {
        const text = buf.toString("utf8");
        const m = /^\*(\d+)\r\n/.exec(text);
        if (!m) return;
        const argc = Number(m[1]);
        const args: string[] = [];
        let pos = m[0].length;
        let ok = true;
        for (let i = 0; i < argc; i++) {
          const h = /^\$(\d+)\r\n/.exec(text.slice(pos));
          if (!h) {
            ok = false;
            break;
          }
          const len = Number(h[1]);
          const start = pos + h[0].length;
          if (Buffer.byteLength(text.slice(start)) < len + 2) {
            ok = false;
            break;
          }
          const val = Buffer.from(text.slice(start))
            .subarray(0, len)
            .toString();
          args.push(val);
          pos = start + val.length + 2;
        }
        if (!ok) return;
        buf = Buffer.from(text.slice(pos));
        log.push(args);
        sock.write(reply(args));
      }
    });
    const live = (k: string) => {
      const e = data.get(k);
      if (!e) return undefined;
      if (e.exp !== null && e.exp <= clock.now) {
        data.delete(k);
        return undefined;
      }
      return e;
    };
    function reply(a: string[]): string {
      const cmd = a[0]!.toUpperCase();
      if (cmd === "AUTH") {
        authed = a[a.length - 1] === requirePassword;
        return authed ? "+OK\r\n" : "-WRONGPASS invalid\r\n";
      }
      if (!authed) return "-NOAUTH Authentication required.\r\n";
      if (cmd === "SELECT") return "+OK\r\n";
      if (cmd === "GET") {
        const e = live(a[1]!);
        return e ? `$${Buffer.byteLength(e.v)}\r\n${e.v}\r\n` : "$-1\r\n";
      }
      if (cmd === "GETDEL") {
        const e = live(a[1]!);
        data.delete(a[1]!);
        return e ? `$${Buffer.byteLength(e.v)}\r\n${e.v}\r\n` : "$-1\r\n";
      }
      if (cmd === "DEL") {
        const had = live(a[1]!) ? 1 : 0;
        data.delete(a[1]!);
        return `:${had}\r\n`;
      }
      if (cmd === "INCR") {
        const e = live(a[1]!);
        const n = Number(e?.v ?? 0) + 1;
        data.set(a[1]!, { v: String(n), exp: e?.exp ?? null });
        return `:${n}\r\n`;
      }
      if (cmd === "EXPIRE") {
        const e = live(a[1]!);
        if (e) e.exp = clock.now + Number(a[2]) * 1000;
        return `:${e ? 1 : 0}\r\n`;
      }
      if (cmd === "TTL") {
        const e = live(a[1]!);
        if (!e) return ":-2\r\n";
        if (e.exp === null) return ":-1\r\n";
        return `:${Math.max(0, Math.ceil((e.exp - clock.now) / 1000))}\r\n`;
      }
      if (cmd === "SET") {
        const opts = a.slice(3).map((x) => x.toUpperCase());
        const existing = live(a[1]!);
        if (opts.includes("XX") && !existing) return "$-1\r\n";
        let exp: number | null = null;
        const ex = opts.indexOf("EX");
        if (ex >= 0) exp = clock.now + Number(a[3 + ex + 1]) * 1000;
        else if (opts.includes("KEEPTTL") && existing) exp = existing.exp;
        data.set(a[1]!, { v: a[2]!, exp });
        return "+OK\r\n";
      }
      if (cmd === "EVAL") {
        const n = runScript(
          {
            get: (k) => live(k)?.v,
            put: (k, v, px) =>
              data.set(k, {
                v,
                exp: px ? clock.now + px : (live(k)?.exp ?? null),
              }),
            del: (k) => data.delete(k),
          },
          a.slice(1),
        );
        return `:${n}\r\n`;
      }
      return `-ERR unknown command '${a[0]}', with args beginning with: '${a[1]}' \r\n`;
    }
  });
  await new Promise<void>((r) => server.listen(0, "127.0.0.1", r));
  const port = (server.address() as net.AddressInfo).port;
  return { port, clock, data, log, close: () => server.close() };
}

describe("RedisClient", () => {
  it("authenticates and runs commands in order, returning each reply to its caller", async () => {
    const fake = await fakeRedis("s3cret");
    const c = new RedisClient({
      url: `redis://:s3cret@127.0.0.1:${fake.port}/2`,
    });
    const results = await Promise.all([
      c.command("SET", "a", "1"),
      c.command("GET", "a"),
      c.command("GET", "missing"),
    ]);
    expect(results).toEqual(["OK", "1", null]);
    expect(fake.log[0]).toEqual(["AUTH", "s3cret"]);
    expect(fake.log[1]).toEqual(["SELECT", "2"]);
    c.close();
    fake.close();
  });

  it("rejects on a wrong password and reconnects for the next command after a failure", async () => {
    const fake = await fakeRedis("right");
    const bad = new RedisClient({
      url: `redis://:wrong@127.0.0.1:${fake.port}`,
    });
    await expect(bad.command("GET", "a")).rejects.toThrow(/WRONGPASS/);
    bad.close();
    const good = new RedisClient({
      url: `redis://:right@127.0.0.1:${fake.port}`,
    });
    expect(await good.command("SET", "a", "1")).toBe("OK");
    good.close();
    fake.close();
  });

  it("does not add up the waits behind a server that never answers", async () => {
    const silent = net.createServer(() => {});
    await new Promise<void>((r) => silent.listen(0, "127.0.0.1", r));
    const { port } = silent.address() as net.AddressInfo;
    const c = new RedisClient({
      url: `redis://127.0.0.1:${port}`,
      timeoutMs: 200,
    });
    const started = Date.now();
    const all = await Promise.allSettled(
      Array.from({ length: 10 }, () => c.command("GET", "a")),
    );
    expect(all.every((r) => r.status === "rejected")).toBe(true);
    expect(Date.now() - started).toBeLessThan(900); // two timeouts, not ten
    c.close();
    silent.close();
  });

  it("leaves what it sent out of an error, as errors are logged", async () => {
    const fake = await fakeRedis();
    const c = new RedisClient({ url: `redis://127.0.0.1:${fake.port}` });
    await expect(c.command("NOPE", "ppm:sess:secret")).rejects.toThrow(
      /^ERR unknown command 'NOPE'$/,
    );
    c.close();
    fake.close();
  });

  it("rejects when nothing is listening", async () => {
    const l = net.createServer();
    await new Promise<void>((r) => l.listen(0, "127.0.0.1", r));
    const port = (l.address() as net.AddressInfo).port;
    await new Promise((r) => l.close(r));
    await expect(
      new RedisClient({
        url: `redis://127.0.0.1:${port}`,
        timeoutMs: 500,
      }).command("GET", "a"),
    ).rejects.toThrow();
  });
});

/** The checks every store must pass, run against the memory store and the Redis store. */
function behaves(
  name: string,
  make: () => Promise<{
    store: SessionStore;
    advance: (s: number) => void;
    done?: () => void;
  }>,
) {
  describe(name, () => {
    it("creates, finds, refreshes and deletes a session", async () => {
      const { store, done } = await make();
      const s = await store.createSession({
        accessToken: "at",
        refreshToken: "rt",
        sessionSeconds: 3600,
        claims,
      });
      expect(s.id.length).toBeGreaterThan(30);
      expect((await store.get(s.id))?.user).toMatchObject({
        sub: "s",
        name: "Ada",
        roles: ["Portfolio.Editor"],
      });
      expect(
        await store.save({ ...s, accessToken: "new", revision: 1 }, 0),
      ).toBe(true);
      expect((await store.get(s.id))?.accessToken).toBe("new");
      await store.delete(s.id);
      expect(await store.get(s.id)).toBeNull();
      expect(await store.get("not-a-real-id-not-a-real-id")).toBeNull();
      expect(await store.get(null)).toBeNull();
      done?.();
    });

    it("neither overwrites nor ends a newer token generation (PR-5)", async () => {
      const { store, done } = await make();
      const s = await store.createSession({
        accessToken: "first",
        refreshToken: "r1",
        sessionSeconds: 3600,
        claims,
      });
      const tokens = async () => {
        const now = await store.get(s.id);
        return [now?.accessToken, now?.refreshToken, now?.revision];
      };
      const second = {
        ...s,
        accessToken: "second",
        refreshToken: "r2",
        revision: 1,
      };
      expect(await store.save(second, 0)).toBe(true);
      // A refresh that also started from generation 0 ends later.
      expect(
        await store.save({ ...s, accessToken: "stale", revision: 1 }, 0),
      ).toBe(false);
      expect(await store.deleteIfUnchanged(s.id, 0)).toBe(false);
      expect(await tokens()).toEqual(["second", "r2", 1]);
      expect(await store.deleteIfUnchanged(s.id, 1)).toBe(true);
      expect(await store.get(s.id)).toBeNull();
      // Nothing brings an ended session back.
      expect(await store.save({ ...second, revision: 2 }, 1)).toBe(false);
      expect(await store.deleteIfUnchanged(s.id, 1)).toBe(false);
      expect(await store.get(s.id)).toBeNull();
      done?.();
    });

    it("spends a login transaction exactly once", async () => {
      const { store, done } = await make();
      // A real state is a 43-character random token (see `randomToken`).
      const state = "Q".repeat(43);
      await store.startTransaction(state, {
        nonce: "n",
        verifier: "v",
        returnTo: "/",
        redirectUri: "r",
        locale: "cy-001",
      });
      const [a, b] = await Promise.all([
        store.takeTransaction(state),
        store.takeTransaction(state),
      ]);
      expect([a, b].filter(Boolean)).toHaveLength(1);
      expect((a ?? b)?.locale).toBe("cy-001");
      expect(await store.takeTransaction("never")).toBeNull();
      done?.();
    });

    it("ends an idle session and says so once; a hard limit ends it regardless", async () => {
      const { store, advance, done } = await make();
      store.setIdleSeconds(1800);
      const s = await store.createSession({
        accessToken: "at",
        sessionSeconds: 8 * 3600,
        claims,
      });
      advance(1700);
      expect(await store.get(s.id)).not.toBeNull();
      advance(1900);
      expect(await store.get(s.id)).toBeNull();
      expect(await store.endedIdle(s.id)).toBe(true);
      expect(await store.endedIdle(s.id)).toBe(false);
      done?.();
    });
  });
}

behaves("MemorySessionStore", async () => {
  let now = 1_000_000;
  const store = new MemorySessionStore(new OidcStore(() => now));
  return { store, advance: (s) => (now += s * 1000) };
});

behaves("RedisSessionStore against a fake server", async () => {
  const fake = await fakeRedis();
  const client = new RedisClient({ url: `redis://127.0.0.1:${fake.port}` });
  const store = new RedisSessionStore(client, () => fake.clock.now);
  return {
    store,
    advance: (s) => (fake.clock.now += s * 1000),
    done: () => {
      client.close();
      fake.close();
    },
  };
});

/** Several replicas over one Redis. `connect` opens a store of its own, as each replica has. */
function acrossReplicas(
  name: string,
  connect: () => Promise<{
    open: () => { store: RedisSessionStore; close: () => void };
    end: () => void;
  }>,
) {
  describe(name, () => {
    const meta = {
      issuer: "i",
      authorization_endpoint: "a",
      token_endpoint: "http://idp/token",
      jwks_uri: "j",
    };
    const cfg = { issuer: "i", clientId: "c", scopes: "openid" };

    it("shares one refresh among the callers of every replica (PR-5)", async () => {
      const { open, end } = await connect();
      const replicas = [];
      for (let i = 0; i < 3; i++) {
        // A module of its own, as a process has: the refreshes shared inside one process are kept there.
        vi.resetModules();
        const mod = await import("../../src/lib/server/oidc-session");
        replicas.push({ ...open(), accessTokenFor: mod.accessTokenFor });
      }
      const s = await replicas[0]!.store.createSession({
        accessToken: "old",
        refreshToken: "r1",
        expiresInSeconds: 10,
        sessionSeconds: 3600,
        claims,
      });
      const spent: string[] = [];
      const fetchFn = (async (_url: string, init: RequestInit) => {
        const used = (init.body as URLSearchParams).get("refresh_token")!;
        const again = spent.includes(used);
        spent.push(used);
        await new Promise((r) => setTimeout(r, 150));
        // A provider that rotates: a refresh token works once.
        if (again) return new Response("reused", { status: 400 });
        return new Response(
          JSON.stringify({
            access_token: "fresh",
            refresh_token: "r2",
            expires_in: 3600,
          }),
        );
      }) as unknown as typeof fetch;
      const tokens = await Promise.all(
        replicas.flatMap((r) =>
          [0, 1].map(async () =>
            r.accessTokenFor(r.store, (await r.store.get(s.id))!, {
              fetchFn,
              cfg,
              meta: async () => meta,
            }),
          ),
        ),
      );
      expect(new Set(replicas.map((r) => r.accessTokenFor)).size).toBe(3);
      expect(spent).toEqual(["r1"]);
      expect(tokens).toEqual(Array(6).fill("fresh"));
      const kept = await replicas[2]!.store.get(s.id);
      expect([kept?.refreshToken, kept?.revision]).toEqual(["r2", 1]);
      await replicas[0]!.store.delete(s.id);
      for (const r of replicas) r.close();
      end();
    });

    it("lets one replica at a time refresh a session, and each free only its own turn", async () => {
      const { open, end } = await connect();
      const [a, b] = [open(), open()];
      // Random, so that a run that died cannot hold up the next one in a real Redis.
      const [id, other] = [randomToken(32), randomToken(32)];
      const first = await a.store.lockRefresh(id);
      expect(first).not.toBeNull();
      expect(await b.store.lockRefresh(id)).toBeNull();
      const free = await b.store.lockRefresh(other);
      expect(free).not.toBeNull();
      await first!.release();
      const second = await b.store.lockRefresh(id);
      expect(second).not.toBeNull();
      await first!.release(); // late: the turn is b's now
      expect(await a.store.lockRefresh(id)).toBeNull();
      await second!.release();
      await free!.release();
      a.close();
      b.close();
      end();
    });
  });
}

acrossReplicas("replicas over a fake Redis", async () => {
  const fake = await fakeRedis();
  fake.clock.now = Date.now();
  return {
    open: () => {
      const c = new RedisClient({ url: `redis://127.0.0.1:${fake.port}` });
      return { store: new RedisSessionStore(c), close: () => c.close() };
    },
    end: () => fake.close(),
  };
});

describe("two deployments on one Redis (SA-21)", () => {
  it("know nothing of each other's sessions, sign-ins or refreshes", async () => {
    const fake = await fakeRedis();
    const client = new RedisClient({ url: `redis://127.0.0.1:${fake.port}` });
    const now = () => fake.clock.now;
    const [a, b, unnamed] = ["acme", "acme-example", ""].map(
      (name) => new RedisSessionStore(client, now, name),
    );
    const s = await a.createSession({
      accessToken: "at",
      sessionSeconds: 3600,
      claims,
    });
    expect(await a.get(s.id)).not.toBeNull();
    expect(await b.get(s.id)).toBeNull();
    expect(await unnamed.get(s.id)).toBeNull();
    expect(await b.save({ ...s, revision: 1 }, 0)).toBe(false);
    expect(await b.deleteIfUnchanged(s.id, 0)).toBe(false);
    // Each has a turn of its own to refresh.
    const turn = await a.lockRefresh(s.id);
    expect(turn).not.toBeNull();
    expect(await a.lockRefresh(s.id)).toBeNull();
    expect(await b.lockRefresh(s.id)).not.toBeNull();
    await b.delete(s.id);
    expect(await a.get(s.id)).not.toBeNull();
    expect(await client.command("GET", `ppm:acme:sess:${s.id}`)).toContain(
      "at",
    );
    client.close();
    fake.close();
  });
});

describe("the Redis store, details", () => {
  it("lets another replica refresh once the lock of one that died lapses", async () => {
    const fake = await fakeRedis();
    const client = new RedisClient({ url: `redis://127.0.0.1:${fake.port}` });
    const store = new RedisSessionStore(client, () => fake.clock.now);
    const id = "D".repeat(43);
    expect(await store.lockRefresh(id)).not.toBeNull();
    fake.clock.now += REFRESH_LOCK_MS - 1;
    expect(await store.lockRefresh(id)).toBeNull();
    fake.clock.now += 1;
    expect(await store.lockRefresh(id)).not.toBeNull();
    client.close();
    fake.close();
  });

  /** A session that needs a refresh, over a connection the test can slow or break. */
  async function failing(
    over: (
      send: () => Promise<unknown>,
      args: (string | number)[],
      clock: { now: number },
    ) => Promise<unknown>,
  ) {
    const fake = await fakeRedis();
    const client = new RedisClient({ url: `redis://127.0.0.1:${fake.port}` });
    const now = () => fake.clock.now;
    const plain = new RedisSessionStore(client, now);
    const s = await plain.createSession({
      accessToken: "old",
      refreshToken: "r1",
      expiresInSeconds: 10,
      sessionSeconds: 3600,
      claims,
    });
    const store = new RedisSessionStore(
      {
        command: ((...args: (string | number)[]) =>
          over(
            () => client.command(...args),
            args,
            fake.clock,
          )) as RedisClient["command"],
      },
      now,
    );
    const fetchFn = vi.fn(
      async () =>
        new Response(
          JSON.stringify({
            access_token: "fresh",
            refresh_token: "r2",
            expires_in: 3600,
          }),
        ),
    );
    const token = () =>
      accessTokenFor(store, s, {
        fetchFn: fetchFn as unknown as typeof fetch,
        cfg: { issuer: "i", clientId: "c", scopes: "openid" },
        meta: async () => ({
          issuer: "i",
          authorization_endpoint: "a",
          token_endpoint: "http://idp/token",
          jwks_uri: "j",
        }),
        now,
      });
    const kept = async () => (await plain.get(s.id))?.refreshToken;
    const done = () => {
      client.close();
      fake.close();
    };
    const advance = (ms: number) => (fake.clock.now += ms);
    return { token, kept, fetchFn, advance, done };
  }

  it("does not spend the refresh token when too little of the lock is left", async () => {
    const t = await failing(async (send, _args, clock) => {
      const reply = await send();
      clock.now += 11_000;
      return reply;
    });
    // The old token has expired meanwhile. The session goes on: the next request tries again.
    await expect(t.token()).rejects.toThrow("in time");
    expect(t.fetchFn).not.toHaveBeenCalled();
    expect(await t.kept()).toBe("r1");
    t.done();
  });

  it("does not spend the refresh token when Redis refuses scripts", async () => {
    const t = await failing(async (send, args) => {
      if (args[0] === "EVAL") throw new Error("NOPERM");
      return send();
    });
    expect(await t.token()).toBe("old"); // while it works
    t.advance(11_000);
    await expect(t.token()).rejects.toThrow("NOPERM");
    expect(t.fetchFn).not.toHaveBeenCalled();
    expect(await t.kept()).toBe("r1");
    t.done();
  });

  it("does not end a session as idle when Redis cannot say when it was last used", async () => {
    const fake = await fakeRedis();
    const client = new RedisClient({ url: `redis://127.0.0.1:${fake.port}` });
    let away = false;
    const store = new RedisSessionStore(
      {
        command: async (...args) => {
          if (away && String(args[1]).startsWith("ppm:seen:"))
            throw new Error("timed out");
          return client.command(...args);
        },
      },
      () => fake.clock.now,
    );
    store.setIdleSeconds(1800);
    const s = await store.createSession({
      accessToken: "at",
      sessionSeconds: 8 * 3600,
      claims,
    });
    for (let minutes = 0; minutes < 40; minutes += 10) {
      fake.clock.now += 600_000;
      expect(await store.get(s.id)).not.toBeNull();
    }
    away = true;
    await expect(store.get(s.id)).rejects.toThrow("timed out");
    away = false;
    expect(await store.get(s.id)).not.toBeNull();
    client.close();
    fake.close();
  });

  it("does not end a session as idle when Redis will not store its last use", async () => {
    const fake = await fakeRedis();
    const client = new RedisClient({ url: `redis://127.0.0.1:${fake.port}` });
    const store = new RedisSessionStore(
      {
        command: async (...args) => {
          if (args[0] === "SET" && String(args[1]).startsWith("ppm:seen:"))
            throw new Error("READONLY");
          return client.command(...args);
        },
      },
      () => fake.clock.now,
    );
    store.setIdleSeconds(1800);
    const s = await store.createSession({
      accessToken: "at",
      sessionSeconds: 8 * 3600,
      claims,
    });
    for (let minutes = 0; minutes < 60; minutes += 10) {
      fake.clock.now += 600_000;
      expect(await store.get(s.id)).not.toBeNull();
    }
    fake.clock.now += 1_800_000;
    expect(await store.get(s.id)).toBeNull(); // idle in truth
    client.close();
    fake.close();
  });

  it("keeps the session when Redis fails at a read", async () => {
    let away = true;
    const t = await failing(async (send, args) => {
      if (args[0] === "GET" && away) throw new Error("Redis is away");
      return send();
    });
    expect(await t.token()).toBe("old"); // while it works
    t.advance(11_000);
    await expect(t.token()).rejects.toThrow("Redis is away");
    expect(t.fetchFn).not.toHaveBeenCalled();
    away = false;
    expect(await t.token()).toBe("fresh");
    t.done();
  });

  it("gives back a lock whose reply was lost, so that the next request can refresh", async () => {
    let lost = false;
    const t = await failing(async (send, args) => {
      const reply = await send();
      if (args[1] === SCRIPT.lock && !lost) {
        lost = true;
        throw new Error("Redis command timed out");
      }
      return reply;
    });
    t.advance(11_000);
    await expect(t.token()).rejects.toThrow("timed out");
    const started = Date.now();
    expect(await t.token()).toBe("fresh");
    expect(Date.now() - started).toBeLessThan(1_000);
    t.done();
  });

  it.each([true, false])(
    "stores the new tokens though the first tries fail (they were stored: %s)",
    async (stored) => {
      let tries = 0;
      const t = await failing(async (send, args) => {
        if (args[1] === SCRIPT.save && ++tries < 4) {
          if (stored) await send();
          throw new Error("Redis command timed out");
        }
        return send();
      });
      expect(await t.token()).toBe("fresh");
      expect(tries).toBe(4);
      expect(await t.kept()).toBe("r2");
      t.done();
    },
  );

  it("keeps the same expiry when it marks a session used, and does not write on every request", async () => {
    const fake = await fakeRedis();
    const client = new RedisClient({ url: `redis://127.0.0.1:${fake.port}` });
    const store = new RedisSessionStore(client, () => fake.clock.now);
    const s = await store.createSession({
      accessToken: "at",
      sessionSeconds: 3600,
      claims,
    });
    const expiry = fake.data.get(`ppm:sess:${s.id}`)!.exp;
    const writes = () => fake.log.filter((a) => a[0] === "SET").length;
    const before = writes();
    await store.get(s.id);
    await store.get(s.id);
    expect(writes()).toBe(before);
    fake.clock.now += 15_000;
    await store.get(s.id);
    expect(writes()).toBe(before + 1);
    expect(fake.data.get(`ppm:sess:${s.id}`)!.exp).toBe(expiry);
    client.close();
    fake.close();
  });

  it("says that it cannot tell when Redis is unreachable, not that the person is signed out", async () => {
    const l = net.createServer();
    await new Promise<void>((r) => l.listen(0, "127.0.0.1", r));
    const port = (l.address() as net.AddressInfo).port;
    await new Promise((r) => l.close(r));
    const store = new RedisSessionStore(
      new RedisClient({ url: `redis://127.0.0.1:${port}`, timeoutMs: 500 }),
    );
    await expect(store.get("a".repeat(43))).rejects.toThrow();
    await expect(
      store.createSession({ accessToken: "at", sessionSeconds: 60, claims }),
    ).rejects.toThrow();
  });

  it("writes refreshed tokens back so another replica sees them", async () => {
    const fake = await fakeRedis();
    const client = new RedisClient({ url: `redis://127.0.0.1:${fake.port}` });
    const store = new RedisSessionStore(client, () => fake.clock.now);
    const s = await store.createSession({
      accessToken: "old",
      refreshToken: "r1",
      expiresInSeconds: 10,
      sessionSeconds: 3600,
      claims,
    });
    const fetchFn = (async () =>
      new Response(
        JSON.stringify({
          access_token: "fresh",
          refresh_token: "r2",
          expires_in: 3600,
        }),
        {
          headers: { "content-type": "application/json" },
        },
      )) as unknown as typeof fetch;
    const meta = {
      issuer: "i",
      authorization_endpoint: "a",
      token_endpoint: "http://idp/token",
      jwks_uri: "j",
    };
    const cfg = { issuer: "i", clientId: "c", scopes: "openid" };
    expect(
      await accessTokenFor(store, s, {
        fetchFn,
        cfg,
        meta: async () => meta,
        now: () => fake.clock.now,
      }),
    ).toBe("fresh");
    const other = new RedisSessionStore(
      new RedisClient({ url: `redis://127.0.0.1:${fake.port}` }),
      () => fake.clock.now,
    );
    const seen = await other.get(s.id);
    expect(seen?.accessToken).toBe("fresh");
    expect(seen?.refreshToken).toBe("r2");
    client.close();
    fake.close();
  });
});

describe("the Redis store refuses what it did not write", () => {
  it("rejects identifiers that are not random tokens before they reach a key", async () => {
    const fake = await fakeRedis();
    const client = new RedisClient({ url: `redis://127.0.0.1:${fake.port}` });
    const store = new RedisSessionStore(client, () => fake.clock.now);
    for (const bad of [
      "",
      "short",
      "a b".repeat(10),
      "x".repeat(200),
      "../../etc/passwd" + "a".repeat(20),
      "ppm:sess:" + "a".repeat(20),
      "a\r\nDEL x".padEnd(30, "a"),
    ]) {
      expect(await store.get(bad)).toBeNull();
      expect(await store.takeTransaction(bad)).toBeNull();
      expect(await store.endedIdle(bad)).toBe(false);
      await expect(
        store.startTransaction(bad, {
          nonce: "n",
          verifier: "v",
          returnTo: "/",
          redirectUri: "r",
          locale: "en-001",
        }),
      ).rejects.toThrow();
    }
    expect(
      fake.log.filter((a) => a[0] !== "INCR" && a[0] !== "EXPIRE"),
    ).toEqual([]);
    client.close();
    fake.close();
  });

  it("treats a corrupt or foreign value under a session key as no session, and removes it", async () => {
    const fake = await fakeRedis();
    const client = new RedisClient({ url: `redis://127.0.0.1:${fake.port}` });
    const store = new RedisSessionStore(client, () => fake.clock.now);
    const id = "A".repeat(43);
    for (const junk of [
      "not json",
      "[]",
      "null",
      '"a string"',
      '{"expiresAt":"soon"}',
      "{}",
    ]) {
      fake.data.set(`ppm:sess:${id}`, { v: junk, exp: null });
      expect(await store.get(id), junk).toBeNull();
      expect(fake.data.has(`ppm:sess:${id}`), `${junk} removed`).toBe(false);
    }
    fake.data.set(`ppm:tx:${id}`, { v: "{broken", exp: null });
    expect(await store.takeTransaction(id)).toBeNull();
    client.close();
    fake.close();
  });

  it("will not let a visitor start unlimited sign-ins", async () => {
    const fake = await fakeRedis();
    const client = new RedisClient({ url: `redis://127.0.0.1:${fake.port}` });
    const store = new RedisSessionStore(client, () => fake.clock.now);
    const tx = {
      nonce: "n",
      verifier: "v",
      returnTo: "/",
      redirectUri: "r",
      locale: "en-001",
    };
    const { MAX_LOGINS_PER_MINUTE } =
      await import("../../src/lib/server/session-store");
    for (let i = 0; i < MAX_LOGINS_PER_MINUTE; i++)
      await store.startTransaction(`state-${String(i).padStart(30, "0")}`, tx);
    await expect(store.startTransaction("x".repeat(40), tx)).rejects.toThrow(
      /too many/,
    );
    // The next minute starts clean.
    fake.clock.now += 61_000;
    await store.startTransaction("y".repeat(40), tx);
    client.close();
    fake.close();
  });

  it("does not resurrect a deleted session when a late refresh writes back", async () => {
    const fake = await fakeRedis();
    const client = new RedisClient({ url: `redis://127.0.0.1:${fake.port}` });
    const store = new RedisSessionStore(client, () => fake.clock.now);
    const s = await store.createSession({
      accessToken: "at",
      sessionSeconds: 3600,
      claims,
    });
    await store.delete(s.id);
    s.accessToken = "late";
    expect(await store.save(s, 0)).toBe(false);
    expect(await store.get(s.id)).toBeNull();
    client.close();
    fake.close();
  });

  it("evicts expired sessions on read, logs delete errors without crashing, and guards invalid ids", async () => {
    const fake = await fakeRedis();
    const client = new RedisClient({ url: `redis://127.0.0.1:${fake.port}` });
    try {
      const store = new RedisSessionStore(client, () => fake.clock.now);
      const s = await store.createSession({
        accessToken: "at",
        sessionSeconds: 60,
        claims,
      });
      // Advance store clock past expiresAt while Redis still holds the key (no TTL expiry on fake map).
      const raw = fake.data.get(`ppm:sess:${s.id}`)!;
      fake.data.set(`ppm:sess:${s.id}`, { v: raw.v, exp: null });
      fake.clock.now += 120_000;
      expect(await store.get(s.id)).toBeNull();
      expect(fake.data.has(`ppm:sess:${s.id}`)).toBe(false);

      // Invalid ids are rejected or treated as absent before touching Redis.
      const commandsBefore = fake.log.length;
      await expect(store.save({ ...s, id: "bad!" }, 0)).rejects.toThrow(
        /not a session id/,
      );
      await expect(store.lockRefresh("bad!")).rejects.toThrow(
        /not a session id/,
      );
      expect(await store.deleteIfUnchanged("bad!", 0)).toBe(false);
      await store.delete(null);
      await store.delete("bad!");
      expect(await store.endedIdle(null)).toBe(false);
      expect(fake.log.length).toBe(commandsBefore);

      // endedIdle returns false rather than throwing if Redis fails.
      const broken = new RedisSessionStore({
        command: async () => {
          throw new Error("redis down");
        },
      } as unknown as RedisClient);
      expect(await broken.endedIdle(s.id)).toBe(false);

      // Corrupt/expired session delete failure is logged and still returns null.
      const errSpy = vi.spyOn(console, "error").mockImplementation(() => {});
      try {
        const deleteFail = new RedisSessionStore(
          {
            command: async (...args: unknown[]) => {
              if (args[0] === "GET") return raw.v;
              throw new Error("read-only");
            },
          } as unknown as RedisClient,
          () => fake.clock.now,
        );
        expect(await deleteFail.get(s.id)).toBeNull();
        expect(errSpy).toHaveBeenCalledWith(
          expect.stringContaining(
            "session store expiry delete failed: read-only",
          ),
        );
      } finally {
        errSpy.mockRestore();
      }
    } finally {
      client.close();
      fake.close();
    }
  });

  it("drops a Redis socket on malformed RESP data and fails queued commands that wait too long", async () => {
    const parser = new RespParser();
    expect(parser.feed(Buffer.from("$-1\r\n*-1\r\n"))).toEqual([null, null]);
    expect(
      parser.feed(
        Buffer.from(
          "-ERR wrong with args beginning with secret-session-id\r\n",
        ),
      )[0],
    ).toEqual(new Error("ERR wrong"));
    expect(() => parser.feed(Buffer.from("$999999999\r\n"))).toThrow(
      /unreasonable bulk length/,
    );
    expect(() => new RespParser().feed(Buffer.from("*2000000\r\n"))).toThrow(
      /unreasonable array length/,
    );
    expect(() => new RespParser().feed(Buffer.from("?weird\r\n"))).toThrow(
      /unexpected RESP type/,
    );
    expect(() => new RedisClient({ url: "http://127.0.0.1:6379" })).toThrow(
      /redis:\/\//,
    );

    // Server sends malformed RESP; client must drop socket and reject.
    const badSockets = new Set<net.Socket>();
    const badServer = net.createServer((sock) => {
      badSockets.add(sock);
      sock.once("data", () => sock.end("!garbage\r\n"));
    });
    await new Promise<void>((r) => badServer.listen(0, "127.0.0.1", r));
    const badPort = (badServer.address() as net.AddressInfo).port;
    const badClient = new RedisClient({
      url: `redis://127.0.0.1:${badPort}`,
      timeoutMs: 500,
    });
    try {
      await expect(badClient.command("PING")).rejects.toThrow(
        /unexpected RESP type/,
      );
    } finally {
      badClient.close();
      for (const s of badSockets) s.destroy();
      await new Promise((r) => badServer.close(r));
    }

    // Server stalls forever on first command; later queued commands fail unsent once they waited timeoutMs.
    const stallSockets = new Set<net.Socket>();
    const stallServer = net.createServer((sock) => {
      stallSockets.add(sock);
    });
    await new Promise<void>((r) => stallServer.listen(0, "127.0.0.1", r));
    const stallPort = (stallServer.address() as net.AddressInfo).port;
    const stallClient = new RedisClient({
      url: `redis://127.0.0.1:${stallPort}`,
      timeoutMs: 80,
    });
    try {
      const first = stallClient.command("PING");
      const second = stallClient.command("PING");
      const third = stallClient.command("PING");
      const [r1, r2, r3] = await Promise.allSettled([first, second, third]);
      expect(r1.status).toBe("rejected");
      expect((r1 as PromiseRejectedResult).reason.message).toMatch(/timed out/);
      expect(r2.status).toBe("rejected");
      expect(r3.status).toBe("rejected");
      const laterReasons = [
        (r2 as PromiseRejectedResult).reason.message,
        (r3 as PromiseRejectedResult).reason.message,
      ];
      expect(laterReasons.some((m) => /too slow/.test(m))).toBe(true);
    } finally {
      stallClient.close();
      for (const s of stallSockets) s.destroy();
      await new Promise((r) => stallServer.close(r));
    }
  });
});

const REAL = process.env.REDIS_TEST_URL;
describe.skipIf(!REAL)("against a real Redis (REDIS_TEST_URL)", () => {
  behaves("RedisSessionStore, real", async () => {
    const client = new RedisClient({ url: REAL! });
    let skew = 0;
    const store = new RedisSessionStore(client, () => Date.now() + skew);
    return {
      store,
      advance: (s) => (skew += s * 1000),
      done: () => client.close(),
    };
  });
  it("keeps the session's end when it stores refreshed tokens", async () => {
    const client = new RedisClient({ url: REAL! });
    const store = new RedisSessionStore(client);
    const s = await store.createSession({
      accessToken: "at",
      sessionSeconds: 3600,
      claims,
    });
    expect(await store.save({ ...s, revision: 1 }, 0)).toBe(true);
    const ttl = await client.command("TTL", `ppm:sess:${s.id}`);
    expect(ttl).toBeGreaterThan(3500);
    expect(ttl).toBeLessThanOrEqual(3600);
    await store.delete(s.id);
    client.close();
  });
  acrossReplicas("replicas over a real Redis", async () => ({
    open: () => {
      const c = new RedisClient({ url: REAL! });
      return { store: new RedisSessionStore(c), close: () => c.close() };
    },
    end: () => {},
  }));
});
