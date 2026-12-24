// The two routes of a direct OpenID Connect sign-in (HD-12), called as SvelteKit calls them, with a provider made here.
// The browser tests go through them once; these are the refusals, each of which must leave the person signed out.

import { createHash, createSign, generateKeyPairSync } from "node:crypto";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { GET as start } from "../../src/routes/signin/oidc/+server";
import { GET as callback } from "../../src/routes/signin/oidc/callback/+server";
import { cookiesFor } from "../../src/lib/server/cookie-config";
import { TX_TTL_MS, resetOidcCaches } from "../../src/lib/server/oidc-session";
import { sessions } from "../../src/lib/server/session-store-instance";

const settings = vi.hoisted(() => ({
  oidc: null as import("../../src/lib/server/oidc").OidcConfig | null,
  redirectUri: undefined as string | undefined,
}));
vi.mock("../../src/lib/server/config", async (original) => {
  const real = await original<typeof import("../../src/lib/server/config")>();
  return {
    ...real,
    oidcConfig: () => settings.oidc,
    oidcOptions: () => ({
      ...real.oidcOptions(),
      redirectUri: settings.redirectUri,
      sessionSeconds: 7200,
    }),
  };
});

const APP = "http://localhost";
/** The code that the provider gives; it signs a person in, so no log may hold it. */
const CODE = "one-time-code";
const names = cookiesFor(new URL(APP));
const pair = generateKeyPairSync("rsa", { modulusLength: 2048 });
const rotated = generateKeyPairSync("rsa", { modulusLength: 2048 });
const jwk = (key: typeof pair, kid: string) => ({
  ...key.publicKey.export({ format: "jwk" }),
  kid,
  use: "sig",
});
const b64 = (o: unknown) =>
  Buffer.from(JSON.stringify(o)).toString("base64url");

let issuers = 0;

/** A provider with an issuer of its own, as the app keeps a provider's metadata and keys. */
function provider() {
  const issuer = `https://idp-${++issuers}.example`;
  const p = {
    issuer,
    up: true,
    /** The issuer that its metadata name. */
    names: issuer,
    /** What the token endpoint was sent. */
    asked: [] as URLSearchParams[],
    /** The nonce of each sign-in, by its state. */
    nonces: new Map<string, string>(),
    keys: [jwk(pair, "k1")],
    keysRead: 0,
    claims: {} as Record<string, unknown>,
    signWith: { key: pair, kid: "k1" },
    tokens: {} as Record<string, unknown>,
    /** The status of the token endpoint. */
    status: 200,
    fetch: (async (input: string | URL, init?: RequestInit) => {
      const url = String(input);
      if (!p.up) throw new TypeError("fetch failed");
      if (url.endsWith("/.well-known/openid-configuration"))
        return Response.json({
          issuer: p.names,
          authorization_endpoint: `${issuer}/authorize`,
          token_endpoint: `${issuer}/token`,
          jwks_uri: `${issuer}/keys`,
        });
      if (url === `${issuer}/keys`) {
        p.keysRead += 1;
        return Response.json({ keys: p.keys });
      }
      if (url !== `${issuer}/token`) throw new Error(`asked for ${url}`);
      p.asked.push(new URLSearchParams(String(init?.body)));
      if (p.status !== 200) return new Response("no", { status: p.status });
      const now = Math.floor(Date.now() / 1000);
      const claims = {
        iss: issuer,
        aud: "ppm",
        sub: "user-1",
        name: "Alice Example",
        iat: now,
        exp: now + 600,
        ...p.claims,
      };
      const head = `${b64({ alg: "RS256", kid: p.signWith.kid, typ: "JWT" })}.${b64(claims)}`;
      const signature = createSign("RSA-SHA256")
        .update(head)
        .sign(p.signWith.key.privateKey)
        .toString("base64url");
      return Response.json({
        access_token: "access-1",
        refresh_token: "refresh-1",
        id_token: `${head}.${signature}`,
        expires_in: 300,
        ...p.tokens,
      });
    }) as typeof fetch,
  };
  settings.oidc = { issuer, clientId: "ppm", scopes: "openid profile" };
  return p;
}

const ATTRIBUTES = {
  httpOnly: true,
  secure: true,
  sameSite: "lax",
  path: "/",
};

/** A browser: the cookies it holds. */
function browser() {
  const jar = new Map<string, { value: string; options: object }>();
  return {
    jar,
    get: (name: string) => jar.get(name)?.value,
    set: (name: string, value: string, options: object) =>
      void jar.set(name, { value, options }),
    // A `__Host-` cookie goes only when it is deleted as it was set.
    delete: (name: string, options: object) => {
      expect(options).toMatchObject(ATTRIBUTES);
      jar.delete(name);
    },
  };
}

/** Where a route sends the browser. */
async function goes(
  route: typeof start | typeof callback,
  path: string,
  cookies: ReturnType<typeof browser>,
  fetchFn: typeof fetch,
  locale?: string,
): Promise<string> {
  const event = {
    url: new URL(path, APP),
    cookies,
    fetch: fetchFn,
    locals: { locale },
  };
  try {
    await route(event as never);
  } catch (e) {
    const to = e as { status: number; location?: string };
    if (to.location) {
      expect(to.status).toBe(303);
      return to.location;
    }
    throw e;
  }
  throw new Error("the route did not redirect");
}

/** Begin a sign-in, and give what the provider was asked. */
async function begin(
  p: ReturnType<typeof provider>,
  cookies: ReturnType<typeof browser>,
  path = "/signin/oidc",
  locale = "cy-001",
) {
  const to = new URL(await goes(start, path, cookies, p.fetch, locale));
  const asked = to.searchParams;
  const state = asked.get("state")!;
  p.nonces.set(state, asked.get("nonce")!);
  p.claims.nonce = asked.get("nonce");
  return { to, asked, state };
}

let said: string[];
beforeEach(() => {
  said = [];
  for (const level of ["warn", "error"] as const)
    vi.spyOn(console, level).mockImplementation(
      (...a) => void said.push(a.join(" ")),
    );
});
afterEach(() => {
  vi.restoreAllMocks();
  settings.oidc = null;
  settings.redirectUri = undefined;
});

describe("starting a sign-in with the provider", () => {
  it("is not there unless a provider is configured", async () => {
    const event = { url: new URL(APP), cookies: browser(), locals: {} };
    await expect(start(event as never)).rejects.toMatchObject({ status: 404 });
    await expect(callback(event as never)).rejects.toMatchObject({
      status: 404,
    });
  });

  it("sends the browser there with a state that this browser alone holds", async () => {
    const p = provider();
    const cookies = browser();
    const { to, asked, state } = await begin(p, cookies);
    expect(to.origin + to.pathname).toBe(`${p.issuer}/authorize`);
    expect(asked.get("redirect_uri")).toBe(`${APP}/signin/oidc/callback`);
    expect(asked.get("code_challenge_method")).toBe("S256");
    expect(cookies.jar.get(names.oidcTx)).toEqual({
      value: state,
      options: { ...ATTRIBUTES, maxAge: TX_TTL_MS / 1000 },
    });
    const again = await begin(p, browser());
    expect(again.state).not.toBe(state);
    expect(again.asked.get("nonce")).not.toBe(asked.get("nonce"));
  });

  it("uses the return address that is set, there and at the exchange", async () => {
    settings.redirectUri = "https://ppm.example/signin/oidc/callback";
    const p = provider();
    const cookies = browser();
    const { asked, state } = await begin(p, cookies);
    expect(asked.get("redirect_uri")).toBe(settings.redirectUri);
    await goes(
      callback,
      `/signin/oidc/callback?state=${state}&code=${CODE}`,
      cookies,
      p.fetch,
    );
    expect(p.asked[0]!.get("redirect_uri")).toBe(settings.redirectUri);
  });

  it("says that sign-in is unavailable when the provider or the session store is away", async () => {
    const p = provider();
    p.up = false;
    const cookies = browser();
    const back = "/cy-001/signin?error=oidc_unavailable";
    expect(await goes(start, "/signin/oidc", cookies, p.fetch, "cy-001")).toBe(
      back,
    );
    const working = provider();
    vi.spyOn(sessions(), "startTransaction").mockRejectedValue(
      new Error("Redis is away"),
    );
    expect(
      await goes(start, "/signin/oidc", cookies, working.fetch, "cy-001"),
    ).toBe(back);
    expect(cookies.jar.size).toBe(0);
    expect(said).toEqual([
      "oidc sign-in not started: the provider's metadata could not be fetched",
      "oidc sign-in not started: session store: Redis is away",
    ]);
  });
});

describe("coming back from the provider", () => {
  const comeBack = (
    p: ReturnType<typeof provider>,
    cookies: ReturnType<typeof browser>,
    query: Record<string, string>,
  ) =>
    goes(
      callback,
      `/signin/oidc/callback?${new URLSearchParams(query)}`,
      cookies,
      p.fetch,
    );

  it("signs the person in, where and in the language they started", async () => {
    const p = provider();
    const cookies = browser();
    const { asked, state } = await begin(
      p,
      cookies,
      "/signin/oidc?return=/plans/7",
    );
    expect(await comeBack(p, cookies, { state, code: CODE })).toBe(
      "/cy-001/plans/7",
    );
    // The code goes with the verifier of the challenge that the provider was shown.
    const sent = p.asked[0]!;
    expect(sent.get("code")).toBe(CODE);
    expect(
      createHash("sha256")
        .update(sent.get("code_verifier")!)
        .digest("base64url"),
    ).toBe(asked.get("code_challenge"));
    const held = cookies.jar.get(names.oidc)!;
    expect(held.options).toEqual({ ...ATTRIBUTES, maxAge: 7200 });
    const session = (await sessions().get(held.value))!;
    expect(session).toMatchObject({
      accessToken: "access-1",
      refreshToken: "refresh-1",
      user: { name: "Alice Example" },
    });
    // The session ends when the app says, and its token when the provider says: 7200 and 300 seconds from now.
    expect(session.expiresAt - session.accessExpiresAt).toBe(6_900_000);
    // The browser holds an id and no token, and the login is spent.
    expect(held.value).not.toContain("access-1");
    expect(cookies.jar.has(names.oidcTx)).toBe(false);
  });

  it("does not return to another site", async () => {
    const p = provider();
    const cookies = browser();
    const { state } = await begin(
      p,
      cookies,
      "/signin/oidc?return=//evil.example/x",
    );
    const to = await comeBack(p, cookies, { state, code: CODE });
    expect(new URL(to, APP).origin).toBe(APP);
  });

  it("reads the provider's keys again when they have changed since", async () => {
    const p = provider();
    const first = browser();
    let { state } = await begin(p, first);
    await comeBack(p, first, { state, code: CODE });
    p.keys = [jwk(rotated, "k2")];
    p.signWith = { key: rotated, kid: "k2" };
    const cookies = browser();
    ({ state } = await begin(p, cookies));
    await comeBack(p, cookies, { state, code: CODE });
    expect(cookies.jar.has(names.oidc)).toBe(true);
    expect(p.keysRead).toBe(2);
  });

  type Case = (
    p: ReturnType<typeof provider>,
    cookies: ReturnType<typeof browser>,
    state: string,
  ) => Promise<Record<string, string>> | Record<string, string>;
  const refused: [string, string, Case][] = [
    // Someone else's sign-in, put into this browser by a link (login CSRF).
    [
      "a state that this browser did not start",
      "oidc",
      (_p, cookies, state) => {
        cookies.jar.delete(names.oidcTx);
        return { state, code: CODE };
      },
    ],
    [
      "a state of another sign-in than the cookie's",
      "oidc",
      async (p, _cookies) => ({
        state: (await begin(p, browser())).state,
        code: CODE,
      }),
    ],
    ["no state", "oidc", () => ({ code: CODE })],
    ["no code", "oidc", (_p, _c, state) => ({ state })],
    [
      "a person who cancelled there",
      "oidc_denied",
      (_p, _c, state) => ({ state, error: "access_denied" }),
    ],
    [
      "an error of another kind there",
      "oidc",
      (_p, _c, state) => ({ state, error: "invalid_scope", code: CODE }),
    ],
    [
      "an answer without an ID token",
      "oidc",
      (p, _c, state) => {
        p.tokens = { id_token: undefined };
        return { state, code: CODE };
      },
    ],
    [
      "metadata that now name another provider",
      "oidc",
      (p, _c, state) => {
        resetOidcCaches();
        p.names = "https://another.example";
        return { state, code: CODE };
      },
    ],
    [
      "an ID token that is not text",
      "oidc",
      (p, _c, state) => {
        p.tokens = { id_token: { a: 1 } };
        return { state, code: CODE };
      },
    ],
    [
      "an ID token of another sign-in",
      "oidc",
      (p, _c, state) => {
        p.claims.nonce = "another";
        return { state, code: CODE };
      },
    ],
    [
      "an ID token for another app",
      "oidc",
      (p, _c, state) => {
        p.claims.aud = "another";
        return { state, code: CODE };
      },
    ],
    [
      "an ID token signed with a key the provider does not list",
      "oidc",
      (p, _c, state) => {
        p.signWith = { key: rotated, kid: "k1" };
        return { state, code: CODE };
      },
    ],
    [
      "an ID token of another provider",
      "oidc",
      (p, _c, state) => {
        p.claims.iss = "https://another.example";
        return { state, code: CODE };
      },
    ],
    [
      "an ID token that has expired",
      "oidc",
      (p, _c, state) => {
        p.claims.exp = Math.floor(Date.now() / 1000) - 3600;
        return { state, code: CODE };
      },
    ],
    [
      "a person of another tenant than the one set",
      "oidc",
      (p, _c, state) => {
        settings.oidc!.tenantId = "tenant-1";
        p.claims.tid = "tenant-2";
        return { state, code: CODE };
      },
    ],
    [
      "a code that the provider does not take",
      "oidc",
      (p, _c, state) => {
        p.status = 400;
        return { state, code: CODE };
      },
    ],
  ];
  it.each(refused)("refuses %s", async (_what, error, arrange) => {
    const p = provider();
    const cookies = browser();
    const { state } = await begin(p, cookies);
    const query = await arrange(p, cookies, state);
    const made = vi.spyOn(sessions(), "createSession");
    const to = new URL(await comeBack(p, cookies, query), APP);
    // In the language the sign-in was started in, when it can be told which sign-in it was.
    expect(to.pathname).toBe(query.state ? "/cy-001/signin" : "/en-001/signin");
    expect(to.search).toBe(`?error=${error}`);
    expect(made).not.toHaveBeenCalled();
    expect(cookies.jar.size).toBe(0);
    // The reason is logged, and no code or token with it.
    expect(said.join("\n")).toMatch(/refused/);
    expect(said.join("\n")).not.toMatch(
      new RegExp(`access-1|refresh-1|eyJ|${CODE}`),
    );
    // Nor can the same link be used again, now that nothing is wrong with it.
    if (query.state) {
      cookies.set(names.oidcTx, query.state, {});
      settings.oidc!.tenantId = undefined;
      Object.assign(p, {
        status: 200,
        names: p.issuer,
        claims: { nonce: p.nonces.get(query.state) },
        tokens: {},
        signWith: { key: pair, kid: "k1" },
      });
      const again = await comeBack(p, cookies, {
        state: query.state,
        code: CODE,
      });
      expect(again).toContain("/signin?error=oidc");
      expect(cookies.jar.has(names.oidc)).toBe(false);
    }
  });

  const outages: [string, Case][] = [
    [
      "the provider goes away meanwhile",
      (p, _c, state) => {
        p.up = false;
        return { state, code: CODE };
      },
    ],
    [
      "the provider's metadata cannot be read again",
      (p, _c, state) => {
        resetOidcCaches();
        p.up = false;
        return { state, code: CODE };
      },
    ],
    [
      "the provider's token endpoint has a fault",
      (p, _c, state) => {
        p.status = 503;
        return { state, code: CODE };
      },
    ],
    [
      "the provider's keys cannot be read",
      (p, _c, state) => {
        p.keys = null as never;
        return { state, code: CODE };
      },
    ],
    [
      "the provider says that it has a fault",
      (_p, _c, state) => ({ state, error: "server_error" }),
    ],
    [
      "the provider says that it is too busy",
      (_p, _c, state) => ({ state, error: "temporarily_unavailable" }),
    ],
    [
      "the new session cannot be stored",
      (_p, _c, state) => {
        vi.spyOn(sessions(), "createSession").mockRejectedValue(
          new Error("Redis is away"),
        );
        return { state, code: CODE };
      },
    ],
  ];
  it.each(outages)(
    "says that sign-in is unavailable, not refused, when %s (AU-191)",
    async (_what, arrange) => {
      const p = provider();
      const cookies = browser();
      const { state } = await begin(p, cookies);
      const query = await arrange(p, cookies, state);
      expect(await comeBack(p, cookies, query)).toBe(
        "/cy-001/signin?error=oidc_unavailable",
      );
      expect(cookies.jar.size).toBe(0);
      expect(said.join("\n")).toMatch(/not finished: /);
      expect(said.join("\n")).not.toMatch(
        new RegExp(`refused|access-1|refresh-1|eyJ|${CODE}`),
      );
    },
  );

  it("does not let the address of the callback write lines into the log (AU-191)", async () => {
    const p = provider();
    const cookies = browser();
    const { state } = await begin(p, cookies);
    const forged = "x\noidc sign-in of Alice";
    await comeBack(p, cookies, { state, error: forged });
    expect(said).toEqual([
      "oidc sign-in refused: provider error not a plain code",
    ]);
  });

  it("says that sign-in is unavailable when the session store is away", async () => {
    const p = provider();
    const cookies = browser();
    const { state } = await begin(p, cookies);
    vi.spyOn(sessions(), "takeTransaction").mockRejectedValue(
      new Error("Redis is away"),
    );
    expect(await comeBack(p, cookies, { state, code: CODE })).toContain(
      "/signin?error=oidc_unavailable",
    );
    expect(cookies.jar.size).toBe(0);
  });
});
