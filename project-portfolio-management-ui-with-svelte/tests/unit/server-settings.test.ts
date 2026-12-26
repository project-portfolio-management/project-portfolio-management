// What the web server makes of its environment (AU-156): the provider, the lengths of a session, the store, the demonstration.
// Each test imports the modules anew, as they read some settings once.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const env = vi.hoisted(() => {
  const names = [
    "PROJECT_PORTFOLIO_MANAGEMENT_API_URL",
    "AUTH_API_URL",
    "OIDC_ISSUER",
    "OIDC_CLIENT_ID",
    "OIDC_CLIENT_SECRET",
    "OIDC_CLIENT_SECRET_FILE",
    "OIDC_SCOPES",
    "OIDC_TENANT_ID",
    "OIDC_IDP_HINT",
    "OIDC_REDIRECT_URI",
    "OIDC_SESSION_HOURS",
    "OIDC_IDLE_MINUTES",
    "OIDC_END_SESSION",
    "OIDC_SESSION_STORE",
    "REDIS_URL",
    "REDIS_URL_FILE",
    "PPM_DEPLOYMENT_ID",
    "PPM_DEMO_MODE",
    "PPM_ENV",
    "PPM_LOCAL_HTTP_COOKIES",
    "CONTACTS_APP_URL",
    "WORKFORCE_APP_URL",
  ];
  const unset = Object.fromEntries(names.map((n) => [n, undefined]));
  return { unset, now: { ...unset } as Record<string, string | undefined> };
});
vi.mock("$app/env/private", () => env.now);

const set = (values: Record<string, string>) => {
  for (const name of Object.keys(values))
    if (!(name in env.unset)) throw new Error(`${name} is not in the mock`);
  Object.assign(env.now, env.unset, values);
};
const config = () => import("../../src/lib/server/config");
const store = () => import("../../src/lib/server/session-store-instance");

let warned: string[];
beforeEach(() => {
  vi.resetModules();
  set({});
  warned = [];
  vi.spyOn(console, "warn").mockImplementation((m) => void warned.push(m));
});
afterEach(() => void vi.restoreAllMocks());

describe("the addresses of the services", () => {
  it("are the ones set, and this machine's when unset or empty", async () => {
    set({ AUTH_API_URL: "" });
    const local = await config();
    expect(local.AUTH_API_URL).toBe("http://localhost:1241");
    expect(local.PROJECT_PORTFOLIO_MANAGEMENT_API_URL).toBe(
      "http://localhost:1241",
    );
    vi.resetModules();
    set({
      AUTH_API_URL: "https://auth.example",
      PROJECT_PORTFOLIO_MANAGEMENT_API_URL: "https://api.example",
    });
    const there = await config();
    expect(there.AUTH_API_URL).toBe("https://auth.example");
    expect(there.PROJECT_PORTFOLIO_MANAGEMENT_API_URL).toBe(
      "https://api.example",
    );
  });
});

describe("the sign-in provider", () => {
  it("is off unless both the issuer and the client are set", async () => {
    const { oidcConfig } = await config();
    for (const values of [
      {},
      { OIDC_ISSUER: "https://idp.example" },
      { OIDC_CLIENT_ID: "ppm" },
      { OIDC_ISSUER: "  ", OIDC_CLIENT_ID: "ppm" },
    ]) {
      set(values);
      expect(oidcConfig(), JSON.stringify(values)).toBeNull();
    }
  });

  it("is a public client that may refresh, with nothing else set", async () => {
    const { oidcConfig } = await config();
    set({ OIDC_ISSUER: " https://idp.example ", OIDC_CLIENT_ID: "ppm\n" });
    expect(oidcConfig()).toEqual({
      issuer: "https://idp.example",
      clientId: "ppm",
      clientSecret: undefined,
      scopes: "openid profile email offline_access",
      tenantId: undefined,
      idpHint: undefined,
    });
  });

  it("takes the secret, the scopes, the tenant and the hint", async () => {
    const { oidcConfig } = await config();
    set({
      OIDC_ISSUER: "https://idp.example",
      OIDC_CLIENT_ID: "ppm",
      OIDC_CLIENT_SECRET: "a-secret",
      OIDC_SCOPES: "openid api",
      OIDC_TENANT_ID: "tenant-1",
      OIDC_IDP_HINT: "entra",
    });
    expect(oidcConfig()).toMatchObject({
      clientSecret: "a-secret",
      scopes: "openid api",
      tenantId: "tenant-1",
      idpHint: "entra",
    });
  });
});

describe("the lengths of a session", () => {
  it.each([
    [undefined, 28_800],
    ["1.5", 5_400],
    // A length that makes no sense must not mean a session without end, or none.
    ["0", 28_800],
    ["-1", 28_800],
    ["long", 28_800],
    ["Infinity", 28_800],
  ])("OIDC_SESSION_HOURS=%s is %i seconds", async (value, seconds) => {
    const { oidcOptions } = await config();
    set(value === undefined ? {} : { OIDC_SESSION_HOURS: value });
    expect(oidcOptions().sessionSeconds).toBe(seconds);
  });

  it.each([
    [undefined, 1_800],
    ["5", 300],
    // Off is a choice, and only this one.
    ["0", 0],
    ["-5", 1_800],
    ["never", 1_800],
    ["", 1_800],
  ])("OIDC_IDLE_MINUTES=%s is %i seconds", async (value, seconds) => {
    const { oidcOptions } = await config();
    set(value === undefined ? {} : { OIDC_IDLE_MINUTES: value });
    expect(oidcOptions().idleSeconds).toBe(seconds);
  });

  it("the idle time is given to the store when the server starts", async () => {
    set({ OIDC_IDLE_MINUTES: "7" });
    const { MemorySessionStore } =
      await import("../../src/lib/server/session-store");
    const told = vi.spyOn(MemorySessionStore.prototype, "setIdleSeconds");
    await import("../../src/hooks.server");
    expect(told).toHaveBeenCalledExactlyOnceWith(420);
  });

  it("the return address is the one set, and otherwise the request's own", async () => {
    const { oidcOptions } = await config();
    expect(oidcOptions().redirectUri).toBeUndefined();
    set({ OIDC_REDIRECT_URI: " https://ppm.example/signin/oidc/callback " });
    expect(oidcOptions().redirectUri).toBe(
      "https://ppm.example/signin/oidc/callback",
    );
  });

  it("the provider's own session is ended only when that is asked for in so many words", async () => {
    const { oidcOptions } = await config();
    for (const [value, on] of [
      ["", false],
      ["1", false],
      ["false", false],
      [" true ", true],
    ] as const) {
      set({ OIDC_END_SESSION: value });
      expect(oidcOptions().endProviderSession, value).toBe(on);
    }
  });
});

describe("the sibling apps", () => {
  it("are linked only at a web address", async () => {
    const { bridgeConfig } = await config();
    set({
      CONTACTS_APP_URL: "https://contacts.example/",
      WORKFORCE_APP_URL: "javascript:alert(1)",
    });
    expect(bridgeConfig()).toEqual({
      contacts: "https://contacts.example",
      workforce: null,
    });
  });
});

describe("the session store", () => {
  it("is this process's memory unless Redis is asked for, and one for the whole process", async () => {
    const { sessions } = await store();
    const { MemorySessionStore } =
      await import("../../src/lib/server/session-store");
    expect(sessions()).toBeInstanceOf(MemorySessionStore);
    expect(sessions()).toBe(sessions());
    expect(warned).toEqual([]);
  });

  it("is Redis, without a warning when it is encrypted and the deployment has a name", async () => {
    set({
      OIDC_SESSION_STORE: " Redis ",
      REDIS_URL: "rediss://redis.example:6379",
      PPM_DEPLOYMENT_ID: "north",
    });
    const { sessions } = await store();
    const { RedisSessionStore } =
      await import("../../src/lib/server/session-store");
    expect(sessions()).toBeInstanceOf(RedisSessionStore);
    expect(warned).toEqual([]);
  });

  it("puts the deployment's name into every key, and none without one (SA-21)", async () => {
    const id = "A".repeat(43);
    for (const [name, key] of [
      ["north", `ppm:north:sess:${id}`],
      ["", `ppm:sess:${id}`],
    ] as const) {
      vi.resetModules();
      set({
        OIDC_SESSION_STORE: "redis",
        REDIS_URL: "rediss://redis.example",
        PPM_DEPLOYMENT_ID: name,
      });
      const { RedisClient } = await import("../../src/lib/server/resp");
      const asked = vi
        .spyOn(RedisClient.prototype, "command")
        .mockResolvedValue(null);
      await (await store()).sessions().get(id);
      expect(asked).toHaveBeenCalledExactlyOnceWith("GET", key);
    }
  });

  it.each([
    ["redis://redis.example:6379", true],
    ["redis://:secret@redis.example", true],
    // Not local, whatever it begins with.
    ["redis://localhost.example:6379", true],
    ["redis://localhost:6379", false],
    ["redis://:secret@127.0.0.1", false],
    ["redis://[::1]:6379/0", false],
  ])("warns of %s, which is not encrypted: %s", async (url, warns) => {
    set({
      OIDC_SESSION_STORE: "redis",
      REDIS_URL: url,
      PPM_DEPLOYMENT_ID: "north",
    });
    (await store()).sessions();
    expect(warned.some((w) => w.includes("not TLS"))).toBe(warns);
    expect(warned.join()).not.toContain("secret");
  });

  it("warns that a deployment without a name may not share its Redis", async () => {
    set({ OIDC_SESSION_STORE: "redis", REDIS_URL: "rediss://redis.example" });
    (await store()).sessions();
    expect(warned).toEqual([expect.stringContaining("PPM_DEPLOYMENT_ID")]);
  });

  it.each([
    [{ OIDC_SESSION_STORE: "redis" }, /needs REDIS_URL/],
    [{ OIDC_SESSION_STORE: "file" }, /memory or redis, not "file"/],
    ...["North", "1st", "a b", "a:b", "a".repeat(64)].map(
      (name) =>
        [
          {
            OIDC_SESSION_STORE: "redis",
            REDIS_URL: "rediss://redis.example",
            PPM_DEPLOYMENT_ID: name,
          },
          /PPM_DEPLOYMENT_ID must be/,
        ] as const,
    ),
  ])("does not start with %o", async (values, why) => {
    set(values);
    const { sessions } = await store();
    expect(() => sessions()).toThrow(why);
  });
});

describe("the demonstration", () => {
  const send = async (email: string) => {
    const { actions } = await import("../../src/routes/signin/+page.server");
    const url = new URL("https://demo.example/signin");
    const cookies = new Map<string, { value: string; options: object }>();
    const asked = vi.fn();
    const answer = await Promise.resolve(
      actions.default!({
        request: new Request(url, {
          method: "POST",
          body: new URLSearchParams({ email }),
        }),
        fetch: asked,
        url,
        cookies: {
          set: (name: string, value: string, options: object) =>
            cookies.set(name, { value, options }),
        },
        locals: { locale: "cy-001" },
      } as never),
    ).catch((e: unknown) => e);
    // It must never write to the address that somebody typed.
    expect(asked).not.toHaveBeenCalled();
    return { answer, cookies: [...cookies.values()] };
  };

  it("is on only when that is said in so many words", async () => {
    const { demoEnabled } = await import("../../src/lib/server/demo");
    for (const [value, on] of [
      ["", false],
      ["1", false],
      ["yes", false],
      [" TRUE ", true],
    ] as const) {
      set({ PPM_DEMO_MODE: value });
      expect(demoEnabled(), value).toBe(on);
    }
  });

  it("signs in its one person, for the length of a session", async () => {
    set({ PPM_DEMO_MODE: "true", OIDC_SESSION_HOURS: "1" });
    const { answer, cookies } = await send(" Example@example.com ");
    expect(answer).toMatchObject({ status: 303, location: "/cy-001/demo" });
    expect(cookies).toEqual([
      {
        value: expect.any(String),
        options: {
          httpOnly: true,
          secure: true,
          sameSite: "lax",
          path: "/",
          maxAge: 3600,
        },
      },
    ]);
    const session = await (await store()).sessions().get(cookies[0]!.value);
    expect(session?.user.name).toBe("Example Person");
    // The session and its token last as long as the cookie.
    expect(Math.abs(session!.expiresAt - Date.now() - 3_600_000)).toBeLessThan(
      60_000,
    );
    const claims = JSON.parse(
      Buffer.from(session!.accessToken.split(".")[2]!, "base64url")
        .subarray(0, -64)
        .toString(),
    ) as { iat: number; exp: number };
    expect(claims.exp - claims.iat).toBe(3600);

    // Its token goes to the service as it is, for there is no provider to ask.
    const service = vi
      .spyOn(globalThis, "fetch")
      .mockResolvedValue(new Response("{}"));
    const { GET } =
      await import("../../src/routes/api/proxy/[...path]/+server");
    const url = new URL("https://demo.example/api/proxy/api/plans");
    const read = () =>
      GET({
        url,
        params: { path: "api/plans" },
        locals: { sessionId: null, oidc: session },
        request: new Request(url),
        fetch: vi.fn(),
      } as never);
    const sent = () =>
      (service.mock.lastCall![1]!.headers as Headers).get("authorization");
    await read();
    expect(sent()).toBe(`Bearer ${session!.accessToken}`);
    // Off again, and with no provider set, a session left from the demonstration is refused locally.
    service.mockClear();
    set({});
    const refused = await read();
    expect(refused.status).toBe(401);
    expect(service).not.toHaveBeenCalled();
  });

  it("refuses every other address", async () => {
    set({ PPM_DEMO_MODE: "true" });
    const { answer, cookies } = await send("someone@example.com");
    expect(answer).toEqual({ sent: false, error: "demo-email" });
    expect(cookies).toEqual([]);
  });
});

describe("secret files (_FILE)", () => {
  it("reads secrets from files, strips one trailing newline, and refuses both or empty/missing files", async () => {
    const { mkdtempSync, rmSync, writeFileSync } = await import("node:fs");
    const { tmpdir } = await import("node:os");
    const { join } = await import("node:path");
    const { readEnvOrFile } = await import("../../src/lib/server/secret-file");
    const dir = mkdtempSync(join(tmpdir(), "ppm-secret-file-"));
    try {
      const secretPath = join(dir, "secret");
      writeFileSync(secretPath, "mounted-secret\r\n");
      expect(readEnvOrFile(undefined, secretPath, "X", "X_FILE")).toBe(
        "mounted-secret",
      );
      expect(readEnvOrFile("direct", undefined, "X", "X_FILE")).toBe("direct");
      expect(readEnvOrFile("   ", "", "X", "X_FILE")).toBeUndefined();
      expect(() => readEnvOrFile("direct", secretPath, "X", "X_FILE")).toThrow(
        "set either X or X_FILE, not both",
      );
      const missingPath = join(dir, "does-not-exist-secret");
      expect(() =>
        readEnvOrFile(undefined, missingPath, "X", "X_FILE"),
      ).toThrow("X_FILE could not be read");
      const emptyPath = join(dir, "empty");
      writeFileSync(emptyPath, "  \n");
      expect(() => readEnvOrFile(undefined, emptyPath, "X", "X_FILE")).toThrow(
        "X_FILE is empty",
      );

      set({
        OIDC_ISSUER: "https://idp.example",
        OIDC_CLIENT_ID: "ppm",
        OIDC_CLIENT_SECRET_FILE: secretPath,
      });
      expect((await config()).oidcConfig()?.clientSecret).toBe(
        "mounted-secret",
      );

      writeFileSync(secretPath, "redis://:secret@redis:6379/0\n");
      set({
        OIDC_SESSION_STORE: "redis",
        REDIS_URL_FILE: secretPath,
        PPM_DEPLOYMENT_ID: "acme",
      });
      expect((await store()).sessions()).toBeTruthy();
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
