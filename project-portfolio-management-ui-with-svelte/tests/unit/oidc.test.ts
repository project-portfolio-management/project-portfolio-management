// The OpenID Connect client (HD-12): token validation, PKCE, discovery, the
// transaction and session store, and the safe-return rule. No network: `fetch` is
// injected and the keys are generated here.

import {
  createHash,
  createSign,
  generateKeyPairSync,
  randomBytes,
} from "node:crypto";
import { describe, expect, it, vi } from "vitest";
import {
  OidcError,
  authorizationUrl,
  discover,
  exchangeCode,
  pkcePair,
  safeReturnPath,
  verifyIdToken,
  type Jwk,
  type OidcConfig,
  type ProviderMetadata,
} from "../../src/lib/server/oidc";
import { OidcStore, accessTokenFor } from "../../src/lib/server/oidc-session";
import {
  MAX_LOGINS_PER_MINUTE,
  MemorySessionStore,
  RedisSessionStore,
} from "../../src/lib/server/session-store";
import { runScript } from "./redis-scripts";

const ISSUER =
  "https://login.example.test/11111111-2222-3333-4444-555555555555/v2.0";
const CLIENT = "client-123";
const CFG: OidcConfig = {
  issuer: ISSUER,
  clientId: CLIENT,
  scopes: "openid profile email",
};
const META: ProviderMetadata = {
  issuer: ISSUER,
  authorization_endpoint: `${ISSUER}/authorize`,
  token_endpoint: `${ISSUER}/token`,
  jwks_uri: `${ISSUER}/keys`,
};

const pair = generateKeyPairSync("rsa", { modulusLength: 2048 });
const jwk: Jwk = {
  ...(pair.publicKey.export({ format: "jwk" }) as Jwk),
  kid: "k1",
  use: "sig",
};
const other = generateKeyPairSync("rsa", { modulusLength: 2048 });

const b64 = (o: unknown) =>
  Buffer.from(JSON.stringify(o)).toString("base64url");
function sign(
  claims: Record<string, unknown>,
  opts: { alg?: string; kid?: string; key?: typeof pair.privateKey } = {},
) {
  const header = {
    alg: opts.alg ?? "RS256",
    kid: opts.kid ?? "k1",
    typ: "JWT",
  };
  const input = `${b64(header)}.${b64(claims)}`;
  const sig = createSign("RSA-SHA256")
    .update(input)
    .sign(opts.key ?? pair.privateKey);
  return `${input}.${sig.toString("base64url")}`;
}
const NOW = 1_800_000_000;
const good = (over: Record<string, unknown> = {}) => ({
  iss: ISSUER,
  aud: CLIENT,
  sub: "user-1",
  exp: NOW + 600,
  iat: NOW,
  nonce: "n-1",
  name: "Alice Example",
  tid: "11111111-2222-3333-4444-555555555555",
  ...over,
});
const expectOk = { issuer: ISSUER, audience: CLIENT, nonce: "n-1", now: NOW };

describe("verifyIdToken", () => {
  it("accepts a well-formed token and returns its claims", () => {
    const c = verifyIdToken(sign(good()), [jwk], expectOk);
    expect(c.sub).toBe("user-1");
    expect(c.name).toBe("Alice Example");
  });

  it("refuses a token signed by another key", () => {
    const t = sign(good(), { key: other.privateKey });
    expect(() => verifyIdToken(t, [jwk], expectOk)).toThrow(/bad signature/);
  });

  it("refuses alg none, HS256 and anything but RS256", () => {
    for (const alg of ["none", "HS256", "ES256", "PS256"]) {
      const t = sign(good(), { alg });
      expect(() => verifyIdToken(t, [jwk], expectOk)).toThrow(/only RS256/);
    }
    // the classic confusion attack: an HMAC token keyed with the public key
    const input = `${b64({ alg: "HS256", kid: "k1" })}.${b64(good())}`;
    expect(() => verifyIdToken(`${input}.AAAA`, [jwk], expectOk)).toThrow(
      OidcError,
    );
  });

  it("refuses a tampered payload", () => {
    const [h, , s] = sign(good()).split(".");
    const forged = `${h}.${b64(good({ sub: "admin" }))}.${s}`;
    expect(() => verifyIdToken(forged, [jwk], expectOk)).toThrow(
      /bad signature/,
    );
  });

  it.each([
    ["issuer", { iss: "https://evil.example/v2.0" }, /wrong issuer/],
    ["audience", { aud: "someone-else" }, /wrong audience/],
    ["nonce", { nonce: "replayed" }, /wrong nonce/],
    ["subject", { sub: "" }, /no subject/],
    ["expiry", { exp: NOW - 3600 }, /expired/],
    ["not-before", { nbf: NOW + 3600 }, /not yet valid/],
  ])("refuses a wrong %s", (_n, over, re) => {
    expect(() => verifyIdToken(sign(good(over)), [jwk], expectOk)).toThrow(re);
  });

  it("accepts an audience list that includes the client, tolerates small clock skew", () => {
    expect(() =>
      verifyIdToken(sign(good({ aud: ["x", CLIENT] })), [jwk], expectOk),
    ).not.toThrow();
    expect(() =>
      verifyIdToken(sign(good({ exp: NOW - 30 })), [jwk], expectOk),
    ).not.toThrow();
  });

  it("enforces the tenant when one is configured", () => {
    const t = sign(good({ tid: "99999999-0000-0000-0000-000000000000" }));
    expect(() =>
      verifyIdToken(t, [jwk], {
        ...expectOk,
        tenantId: "11111111-2222-3333-4444-555555555555",
      }),
    ).toThrow(/wrong tenant/);
    expect(() =>
      verifyIdToken(sign(good()), [jwk], {
        ...expectOk,
        tenantId: "11111111-2222-3333-4444-555555555555",
      }),
    ).not.toThrow();
  });

  it("picks the key by kid and refuses an unknown kid", () => {
    expect(() =>
      verifyIdToken(sign(good(), { kid: "unknown" }), [jwk], expectOk),
    ).toThrow(/no matching signing key/);
  });

  it("refuses a header or claims that are JSON but no object, as a bad token and not as a fault (AU-191)", () => {
    const [h, c, s] = sign(good()).split(".");
    for (const t of [
      `${b64(null)}.${c}.${s}`,
      `${h}.${b64(null)}.${s}`,
      7,
      [sign(good())],
    ])
      expect(() => verifyIdToken(t as string, [jwk], expectOk)).toThrow(
        OidcError,
      );
  });

  it("refuses malformed input", () => {
    for (const bad of ["", "a.b", "a.b.c.d", "!!!.???.***"]) {
      expect(() => verifyIdToken(bad, [jwk], expectOk)).toThrow(OidcError);
    }
  });
});

describe("PKCE and the authorization URL", () => {
  it("the challenge is the S256 of the verifier, and verifiers are unique and long enough", () => {
    const a = pkcePair();
    const b = pkcePair();
    expect(a.verifier).not.toBe(b.verifier);
    expect(a.verifier.length).toBeGreaterThanOrEqual(43);
    expect(a.challenge).toBe(
      createHash("sha256").update(a.verifier).digest("base64url"),
    );
  });

  it("carries state, nonce, challenge, the exact redirect URI, and always asks for openid", () => {
    const url = new URL(
      authorizationUrl(
        META,
        { ...CFG, scopes: "profile email", idpHint: "entra" },
        {
          state: "s1",
          nonce: "n1",
          challenge: "c1",
          redirectUri: "https://app.example/signin/oidc/callback",
        },
      ),
    );
    expect(url.origin + url.pathname).toBe(META.authorization_endpoint);
    const q = url.searchParams;
    expect(q.get("response_type")).toBe("code");
    expect(q.get("client_id")).toBe(CLIENT);
    expect(q.get("redirect_uri")).toBe(
      "https://app.example/signin/oidc/callback",
    );
    expect(q.get("scope")?.split(" ")).toEqual(["openid", "profile", "email"]);
    expect(q.get("state")).toBe("s1");
    expect(q.get("nonce")).toBe("n1");
    expect(q.get("code_challenge")).toBe("c1");
    expect(q.get("code_challenge_method")).toBe("S256");
    expect(q.get("kc_idp_hint")).toBe("entra");
  });
});

describe("discover", () => {
  const reply = (body: unknown, status = 200) =>
    vi.fn(
      async () => new Response(JSON.stringify(body), { status }),
    ) as unknown as typeof fetch;

  it("returns the metadata when the issuer matches", async () => {
    const meta = await discover(reply(META), ISSUER);
    expect(meta.token_endpoint).toBe(META.token_endpoint);
  });

  it("refuses an issuer that differs, or a template (Entra common)", async () => {
    await expect(
      discover(reply({ ...META, issuer: "https://evil.example" }), ISSUER),
    ).rejects.toThrow(/different issuer/);
    await expect(
      discover(
        reply({
          ...META,
          issuer: "https://login.example.test/{tenantid}/v2.0",
        }),
        ISSUER,
      ),
    ).rejects.toThrow(/template|specific tenant/);
  });

  it("refuses a failing or incomplete document", async () => {
    await expect(discover(reply({}, 500), ISSUER)).rejects.toThrow(OidcError);
    const { token_endpoint: _t, ...partial } = META;
    await expect(discover(reply(partial), ISSUER)).rejects.toThrow(
      /no token_endpoint/,
    );
  });
});

describe("exchangeCode", () => {
  it("posts the code with the PKCE verifier and the client id, and returns the tokens", async () => {
    let seen: URLSearchParams | undefined;
    const f = vi.fn(async (_u: unknown, init?: RequestInit) => {
      seen = init?.body as URLSearchParams;
      return new Response(
        JSON.stringify({
          access_token: "at",
          id_token: "it",
          expires_in: 3599,
        }),
      );
    }) as unknown as typeof fetch;
    const t = await exchangeCode(
      f,
      META,
      { ...CFG, clientSecret: "shh" },
      {
        code: "abc",
        verifier: "ver",
        redirectUri: "https://app.example/cb",
      },
    );
    expect(t.access_token).toBe("at");
    expect(seen?.get("grant_type")).toBe("authorization_code");
    expect(seen?.get("code")).toBe("abc");
    expect(seen?.get("code_verifier")).toBe("ver");
    expect(seen?.get("client_id")).toBe(CLIENT);
    expect(seen?.get("client_secret")).toBe("shh");
  });

  it("fails on a rejected exchange without echoing the response", async () => {
    const f = vi.fn(
      async () => new Response("secret detail", { status: 400 }),
    ) as unknown as typeof fetch;
    const err = await exchangeCode(f, META, CFG, {
      code: "x",
      verifier: "v",
      redirectUri: "r",
    }).catch((e: Error) => e);
    expect(err).toBeInstanceOf(OidcError);
    expect((err as Error).message).not.toContain("secret detail");
  });
});

describe("safeReturnPath", () => {
  it("keeps a same-site path, query and fragment", () => {
    expect(safeReturnPath("/plans?x=1#top")).toBe("/plans?x=1#top");
    expect(safeReturnPath("/")).toBe("/");
  });
  it.each([
    "https://evil.example/",
    "//evil.example/",
    "/\\evil.example",
    "javascript:alert(1)",
    "/ok\nHeader: x",
    "plans",
    "",
    null,
    undefined,
  ])("turns %j into /", (raw) => {
    expect(safeReturnPath(raw as string)).toBe("/");
  });
});

describe("OidcStore", () => {
  const claims = {
    iss: ISSUER,
    sub: "u1",
    aud: CLIENT,
    exp: NOW,
    name: "Alice",
    roles: ["a"],
  };

  it("a login transaction is single use and expires", () => {
    let now = 1000;
    const s = new OidcStore(() => now);
    s.startTransaction("st", {
      nonce: "n",
      verifier: "v",
      returnTo: "/",
      redirectUri: "r",
      locale: "en-001",
    });
    expect(s.takeTransaction("st")?.nonce).toBe("n");
    expect(s.takeTransaction("st")).toBeNull();
    s.startTransaction("st2", {
      nonce: "n",
      verifier: "v",
      returnTo: "/",
      redirectUri: "r",
      locale: "en-001",
    });
    now += 11 * 60 * 1000;
    expect(s.takeTransaction("st2")).toBeNull();
    expect(s.takeTransaction("never")).toBeNull();
  });

  it("a session is found by its id, ends at its hard limit, and can be deleted", () => {
    let now = 0;
    const s = new OidcStore(() => now);
    const a = s.createSession({
      accessToken: "at",
      sessionSeconds: 60,
      claims,
    });
    expect(a.id.length).toBeGreaterThanOrEqual(43);
    expect(s.get(a.id)?.user).toMatchObject({
      sub: "u1",
      name: "Alice",
      roles: ["a"],
    });
    expect(s.get("nope")).toBeNull();
    expect(s.get(null)).toBeNull();
    now = 61_000;
    expect(s.get(a.id)).toBeNull();
    const b = s.createSession({
      accessToken: "at",
      sessionSeconds: 60,
      claims,
    });
    s.delete(b.id);
    expect(s.get(b.id)).toBeNull();
  });

  it("memory is bounded", () => {
    const s = new OidcStore(() => 0, 3);
    for (let i = 0; i < 20; i++)
      s.createSession({ accessToken: "t", sessionSeconds: 60, claims });
    expect(s.size).toBeLessThanOrEqual(3);
  });

  it("session ids are unpredictable", () => {
    const s = new OidcStore();
    const ids = new Set(
      Array.from(
        { length: 50 },
        () =>
          s.createSession({ accessToken: "t", sessionSeconds: 60, claims }).id,
      ),
    );
    expect(ids.size).toBe(50);
    void randomBytes;
  });
});

describe("accessTokenFor", () => {
  const claims = {
    iss: ISSUER,
    sub: "u1",
    aud: CLIENT,
    exp: NOW,
    name: "Alice",
  };
  const store = () => {
    let now = 0;
    const s = new OidcStore(() => now);
    return { s, advance: (ms: number) => (now += ms), now: () => now };
  };

  it("returns the current token while it is fresh", async () => {
    const { s, now } = store();
    const sess = s.createSession({
      accessToken: "fresh",
      expiresInSeconds: 3600,
      sessionSeconds: 7200,
      claims,
    });
    const f = vi.fn() as unknown as typeof fetch;
    expect(
      await accessTokenFor(new MemorySessionStore(s), sess, {
        fetchFn: f,
        cfg: CFG,
        meta: async () => META,
        now,
      }),
    ).toBe("fresh");
    expect(f).not.toHaveBeenCalled();
  });

  it("refreshes a token about to expire, and keeps the new refresh token", async () => {
    const { s, advance, now } = store();
    const sess = s.createSession({
      accessToken: "old",
      refreshToken: "r1",
      expiresInSeconds: 60,
      sessionSeconds: 7200,
      claims,
    });
    advance(45_000);
    const f = vi.fn(
      async () =>
        new Response(
          JSON.stringify({
            access_token: "new",
            refresh_token: "r2",
            expires_in: 3600,
          }),
        ),
    ) as unknown as typeof fetch;
    expect(
      await accessTokenFor(new MemorySessionStore(s), sess, {
        fetchFn: f,
        cfg: CFG,
        meta: async () => META,
        now,
      }),
    ).toBe("new");
    expect(sess.refreshToken).toBe("r2");
    expect(s.get(sess.id)).not.toBeNull();
  });

  it("ends the session when it cannot be refreshed", async () => {
    const { s, advance, now } = store();
    const noRefresh = s.createSession({
      accessToken: "x",
      expiresInSeconds: 10,
      sessionSeconds: 7200,
      claims,
    });
    advance(20_000);
    const f = vi.fn() as unknown as typeof fetch;
    expect(
      await accessTokenFor(new MemorySessionStore(s), noRefresh, {
        fetchFn: f,
        cfg: CFG,
        meta: async () => META,
        now,
      }),
    ).toBeNull();
    expect(s.get(noRefresh.id)).toBeNull();

    const failing = s.createSession({
      accessToken: "x",
      refreshToken: "r",
      expiresInSeconds: 10,
      sessionSeconds: 7200,
      claims,
    });
    advance(20_000);
    const bad = vi.fn(
      async () => new Response("no", { status: 400 }),
    ) as unknown as typeof fetch;
    expect(
      await accessTokenFor(new MemorySessionStore(s), failing, {
        fetchFn: bad,
        cfg: CFG,
        meta: async () => META,
        now,
      }),
    ).toBeNull();
    expect(s.get(failing.id)).toBeNull();
  });

  describe("a provider that does not refresh (PR-10)", () => {
    const answer = (status: number, body = "{}") =>
      vi.fn(async () => new Response(body, { status }));
    const signedIn = () => {
      const at = store();
      const sess = at.s.createSession({
        accessToken: "old",
        refreshToken: "r1",
        expiresInSeconds: 60,
        sessionSeconds: 7200,
        claims,
      });
      const ask = (f: unknown, meta = async () => META) =>
        accessTokenFor(
          new MemorySessionStore(at.s),
          { ...sess },
          { fetchFn: f as typeof fetch, cfg: CFG, meta, now: at.now },
        );
      const renewed = answer(
        200,
        '{"access_token":"new","refresh_token":"r2","expires_in":3600}',
      );
      return { ...at, sess, ask, renewed };
    };
    const noAnswer = vi.fn(async () => {
      throw new TypeError("fetch failed");
    });

    it.each([
      ["no answer", noAnswer],
      ["304", vi.fn(async () => new Response(null, { status: 304 }))],
      ["408", answer(408)],
      ["429", answer(429)],
      ["500", answer(500)],
      ["503", answer(503)],
      ["a page instead of tokens", answer(200, "<html>")],
      ["no token", answer(200)],
      ["null", answer(200, "null")],
    ])("keeps the session when it cannot answer: %s", async (_name, f) => {
      const { s, sess, advance, ask, renewed } = signedIn();
      advance(45_000);
      expect(await ask(f)).toBe("old"); // it still works for 15 s
      advance(16_000);
      await expect(ask(f)).rejects.toThrow(OidcError);
      expect(s.get(sess.id)?.refreshToken).toBe("r1");
      expect(await ask(renewed)).toBe("new");
    });

    it.each([400, 401, 403])(
      "ends the session when it refuses: %i",
      async (status) => {
        const { s, sess, advance, ask } = signedIn();
        advance(45_000);
        expect(await ask(answer(status))).toBeNull();
        expect(s.get(sess.id)).toBeNull();
      },
    );

    it("does not hold up a request for a slow provider while the old token works", async () => {
      vi.useFakeTimers();
      try {
        const { s, sess, advance, ask } = signedIn();
        advance(45_000);
        let reply!: (r: Response) => void;
        const slow = vi.fn(
          () => new Promise<Response>((resolve) => (reply = resolve)),
        );
        const first = ask(slow);
        await vi.advanceTimersByTimeAsync(2_100);
        expect(await Promise.race([first, "waiting"])).toBe("old");
        // The refresh goes on, and the next request shares it.
        const second = ask(slow);
        await vi.advanceTimersByTimeAsync(100);
        reply(new Response('{"access_token":"new","refresh_token":"r2"}'));
        expect(await second).toBe("new");
        expect(slow).toHaveBeenCalledTimes(1);
        expect(s.get(sess.id)?.refreshToken).toBe("r2");
      } finally {
        vi.useRealTimers();
      }
    });

    it("asks for the provider's metadata only to refresh, and keeps the session without it", async () => {
      const { s, sess, advance, now, ask, renewed } = signedIn();
      const down = vi.fn(async () => {
        throw new OidcError("metadata", "down");
      });
      expect(await ask(renewed, down)).toBe("old");
      expect(down).not.toHaveBeenCalled();
      advance(61_000);
      await expect(ask(renewed, down)).rejects.toThrow("down");
      expect(renewed).not.toHaveBeenCalled();
      expect(s.get(sess.id)).not.toBeNull();
      // With no refresh token there is nothing to ask it.
      const bare = s.createSession({
        accessToken: "x",
        expiresInSeconds: 10,
        sessionSeconds: 7200,
        claims,
      });
      advance(20_000);
      const deps = {
        fetchFn: renewed as unknown as typeof fetch,
        cfg: CFG,
        meta: down,
        now,
      };
      expect(
        await accessTokenFor(new MemorySessionStore(s), bare, deps),
      ).toBeNull();
      expect(down).toHaveBeenCalledTimes(1);
      expect(s.get(bare.id)).toBeNull();
    });
  });

  it("shares one refresh across simultaneous callers with rotating refresh tokens (PR-5)", async () => {
    const { s, advance, now } = store();
    const sess = s.createSession({
      accessToken: "old",
      refreshToken: "r1",
      expiresInSeconds: 60,
      sessionSeconds: 7200,
      claims,
    });
    advance(45_000);
    let release!: () => void;
    const gate = new Promise<void>((r) => (release = r));
    let calls = 0;
    const f = vi.fn(async () => {
      calls++;
      await gate;
      // Rotating provider: only the first refresh succeeds; a second call with r1 fails.
      if (calls > 1) return new Response("reused", { status: 400 });
      return new Response(
        JSON.stringify({
          access_token: "rotated",
          refresh_token: "r2",
          expires_in: 3600,
        }),
      );
    }) as unknown as typeof fetch;
    const mem = new MemorySessionStore(s);
    const p1 = accessTokenFor(mem, sess, {
      fetchFn: f,
      cfg: CFG,
      meta: async () => META,
      now,
    });
    const p2 = accessTokenFor(
      mem,
      { ...sess },
      { fetchFn: f, cfg: CFG, meta: async () => META, now },
    );
    release();
    const [t1, t2] = await Promise.all([p1, p2]);
    expect(calls).toBe(1);
    expect(t1).toBe("rotated");
    expect(t2).toBe("rotated");
    expect(s.get(sess.id)?.refreshToken).toBe("r2");
  });

  it("does not resurrect a session deleted while a refresh is in flight (PR-5)", async () => {
    const { s, advance, now } = store();
    const sess = s.createSession({
      accessToken: "old",
      refreshToken: "r1",
      expiresInSeconds: 60,
      sessionSeconds: 7200,
      claims,
    });
    advance(45_000);
    const mem = new MemorySessionStore(s);
    const f = vi.fn(async () => {
      await mem.delete(sess.id);
      return new Response(
        JSON.stringify({
          access_token: "late",
          refresh_token: "r2",
          expires_in: 3600,
        }),
      );
    }) as unknown as typeof fetch;
    expect(
      await accessTokenFor(mem, sess, {
        fetchFn: f,
        cfg: CFG,
        meta: async () => META,
        now,
      }),
    ).toBeNull();
    expect(s.get(sess.id)).toBeNull();
  });

  it("uses the tokens another replica stored while this one waited, and asks for none (PR-5)", async () => {
    const { s, advance, now } = store();
    const sess = s.createSession({
      accessToken: "old",
      refreshToken: "r1",
      expiresInSeconds: 60,
      sessionSeconds: 7200,
      claims,
    });
    const before = { ...sess };
    advance(45_000);
    const mem = new MemorySessionStore(s);
    const next = {
      ...sess,
      accessToken: "theirs",
      refreshToken: "r2",
      accessExpiresAt: now() + 3600_000,
      revision: 1,
    };
    expect(await mem.save(next, 0)).toBe(true);
    const f = vi.fn() as unknown as typeof fetch;
    const deps = { fetchFn: f, cfg: CFG, meta: async () => META, now };
    expect(await accessTokenFor(mem, before, deps)).toBe("theirs");
    expect(f).not.toHaveBeenCalled();
    expect(before.refreshToken).toBe("r2");
  });

  it("waits for another replica's tokens, even short-lived ones, and not for ever (PR-5)", async () => {
    vi.useFakeTimers();
    try {
      const { s, advance, now } = store();
      const make = () =>
        s.createSession({
          accessToken: "old",
          refreshToken: "r1",
          expiresInSeconds: 60,
          sessionSeconds: 7200,
          claims,
        });
      const [answered, left] = [make(), make()];
      const mem = new MemorySessionStore(s);
      mem.lockRefresh = (async () => null) as never; // another holds both
      advance(45_000);
      const f = vi.fn() as unknown as typeof fetch;
      const deps = { fetchFn: f, cfg: CFG, meta: async () => META, now };
      const first = accessTokenFor(mem, { ...answered }, deps);
      const second = accessTokenFor(mem, { ...left }, deps);
      await vi.advanceTimersByTimeAsync(1_000);
      // Lives for less than the 30 s before its end at which a token is refreshed.
      const next = {
        ...answered,
        accessToken: "theirs",
        accessExpiresAt: now() + 20_000,
        revision: 1,
      };
      expect(await mem.save(next, 0)).toBe(true);
      await vi.advanceTimersByTimeAsync(1_000);
      expect(await first).toBe("theirs");
      // Nobody answered for the other within 2 s: its own token still works for 15 s.
      await vi.advanceTimersByTimeAsync(200);
      expect(await Promise.race([second, "waiting"])).toBe("old");
      // Once it has expired there is nothing to use: wait until the lock must have lapsed.
      advance(16_000);
      const third = accessTokenFor(mem, { ...left }, deps).catch(
        (e: Error) => e.message,
      );
      // It shares what `second` began 2 s before.
      await vi.advanceTimersByTimeAsync(29_000);
      expect(await Promise.race([third, "waiting"])).toBe("waiting");
      await vi.advanceTimersByTimeAsync(2_000);
      expect(await Promise.race([third, "waiting"])).toMatch(/in time/);
      expect(s.get(left.id)).not.toBeNull();
      expect(f).not.toHaveBeenCalled();
    } finally {
      vi.useRealTimers();
    }
  });

  it("does not delete a session when another replica already rotated it (PR-5)", async () => {
    const { s, advance, now } = store();
    const sess = s.createSession({
      accessToken: "old",
      refreshToken: "r1",
      expiresInSeconds: 60,
      sessionSeconds: 7200,
      claims,
    });
    advance(45_000);
    const mem = new MemorySessionStore(s);
    const staleCopy = { ...sess };
    const f = vi.fn(async () => {
      // Simulate another replica rotating the stored session before our refresh rejects.
      const live = s.get(sess.id)!;
      live.accessToken = "replica-fresh";
      live.refreshToken = "r2";
      live.accessExpiresAt = now() + 3600_000;
      live.revision = 1;
      return new Response("invalid_grant", { status: 400 });
    }) as unknown as typeof fetch;
    expect(
      await accessTokenFor(mem, staleCopy, {
        fetchFn: f,
        cfg: CFG,
        meta: async () => META,
        now,
      }),
    ).toBe("replica-fresh");
    expect(s.get(sess.id)?.accessToken).toBe("replica-fresh");
  });

  it("Redis idle-touch writes only activity metadata and never clobbers refreshed tokens (PR-5)", async () => {
    let t = 1_000_000;
    const kv = new Map<string, string>();
    const writes: string[] = [];
    const mockRedis = {
      async command(...args: (string | number)[]) {
        const op = String(args[0]);
        const key = String(args[1]);
        if (op === "GET") return kv.get(key) ?? null;
        if (op === "SET") {
          writes.push(key);
          if (args.includes("XX") && !kv.has(key)) return null;
          kv.set(key, String(args[2]));
          return "OK";
        }
        if (op === "DEL") {
          kv.delete(key);
          return 1;
        }
        if (op === "EVAL")
          return runScript(
            {
              get: (k) => kv.get(k),
              put: (k, v) => void kv.set(k, v),
              del: (k) => kv.delete(k),
            },
            args.slice(1).map(String),
          );
        return null;
      },
    };
    const storeA = new RedisSessionStore(mockRedis, () => t);
    storeA.setIdleSeconds(1800);
    const created = await storeA.createSession({
      accessToken: "v1",
      refreshToken: "r1",
      expiresInSeconds: 60,
      sessionSeconds: 3600,
      claims,
    });
    // Advance past TOUCH_EVERY_MS so get() performs an idle touch.
    t += 15_000;
    const touched = await storeA.get(created.id);
    expect(touched?.accessToken).toBe("v1");
    expect(writes).toEqual([
      `ppm:sess:${created.id}`,
      `ppm:seen:${created.id}`,
    ]);
    // Another replica writes refreshed tokens; idle touch wrote only ppm:seen, never ppm:sess.
    await storeA.save(
      { ...created, accessToken: "v2", refreshToken: "r2", revision: 1 },
      0,
    );
    const latest = await storeA.get(created.id);
    expect(latest?.accessToken).toBe("v2");
    expect(latest?.lastSeenAt).toBe(t);
  });
});

describe("the idle timeout (RG-2)", () => {
  const claims = {
    iss: "i",
    sub: "s",
    aud: "a",
    exp: 9e9,
    name: "Ada",
  } as never;
  const make = (idleSeconds: number) => {
    let now = 1_000_000;
    const store = new OidcStore(() => now, 100, idleSeconds);
    const s = store.createSession({
      accessToken: "at",
      sessionSeconds: 8 * 3600,
      claims,
    });
    return { store, s, advance: (seconds: number) => (now += seconds * 1000) };
  };

  it("ends a session that sat idle, and says it was the idle timeout once", () => {
    const { store, s, advance } = make(1800);
    advance(1799);
    expect(store.get(s.id)).not.toBeNull();
    advance(1800);
    expect(store.get(s.id)).toBeNull();
    expect(store.endedIdle(s.id)).toBe(true);
    expect(store.endedIdle(s.id)).toBe(false);
  });

  it("is sliding: each use pushes the idle end back", () => {
    const { store, s, advance } = make(1800);
    for (let i = 0; i < 10; i++) {
      advance(1000);
      expect(store.get(s.id)).not.toBeNull();
    }
  });

  it("does not outlast the hard limit however busy the person is", () => {
    const { store, s, advance } = make(1800);
    for (let i = 0; i < 40; i++) {
      advance(1000);
      store.get(s.id);
    }
    advance(8 * 3600);
    expect(store.get(s.id)).toBeNull();
    expect(store.endedIdle(s.id)).toBe(false);
  });

  it("is off when set to zero", () => {
    const { store, s, advance } = make(0);
    advance(7 * 3600);
    expect(store.get(s.id)).not.toBeNull();
  });

  it("RedisSessionStore.startTransaction heals an orphaned rate-limit key with no TTL", async () => {
    const calls: (string | number)[][] = [];
    const store = new RedisSessionStore(
      {
        async command(...args) {
          calls.push(args);
          if (args[0] === "INCR") return MAX_LOGINS_PER_MINUTE + 1;
          if (args[0] === "TTL") return -1;
          return 1;
        },
      },
      () => 120_000,
    );
    await expect(
      store.startTransaction("A".repeat(32), {
        verifier: "v",
        nonce: "n",
        returnTo: "/",
      }),
    ).rejects.toThrow(/too many sign-ins/);
    expect(calls).toEqual([
      ["INCR", "ppm:txrate:2"],
      ["TTL", "ppm:txrate:2"],
      ["EXPIRE", "ppm:txrate:2", 120],
    ]);
  });
});
