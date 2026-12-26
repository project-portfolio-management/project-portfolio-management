// The API proxy as SvelteKit calls it: what it sends on and to whom, and what it refuses. When nobody can say who is signed in
// (PR-10, AU-177) the service is not called.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  DELETE,
  GET,
  PATCH,
  POST,
  PUT,
} from "../../src/routes/api/proxy/[...path]/+server";
import {
  AUTH_API_URL,
  PROJECT_PORTFOLIO_MANAGEMENT_API_URL,
} from "../../src/lib/server/config";
import { sessions } from "../../src/lib/server/session-store-instance";

const provider = vi.hoisted(() => ({ on: false }));
vi.mock("../../src/lib/server/config", async (original) => ({
  ...(await original<typeof import("../../src/lib/server/config")>()),
  oidcConfig: () =>
    provider.on ? { issuer: "https://idp.example", clientId: "ppm" } : null,
}));

const call = (locals: object, authFetch: typeof fetch = fetch) => {
  const url = new URL("http://localhost/api/proxy/api/plans");
  return POST({
    url,
    params: { path: "api/plans" },
    locals: { sessionId: null, oidc: null, ...locals },
    request: new Request(url, { method: "POST", body: "{}" }),
    fetch: authFetch,
  } as never) as Promise<Response>;
};

describe("the API proxy", () => {
  it("answers 503 without calling the service when the session store is away", async () => {
    const service = vi.spyOn(globalThis, "fetch");
    try {
      const res = await call({ oidcUnavailable: true });
      expect(res.status).toBe(503);
      expect(await res.json()).toMatchObject({
        status: 503,
        code: "sign_in_unavailable",
        detail: expect.stringContaining("try again"),
      });
      expect(service).not.toHaveBeenCalled();
    } finally {
      service.mockRestore();
    }
  });

  it("answers 503 without calling the service when the authentication service cannot answer", async () => {
    const service = vi.spyOn(globalThis, "fetch");
    const log = vi.spyOn(console, "error").mockImplementation(() => {});
    try {
      for (const down of [
        vi.fn().mockResolvedValue(new Response(null, { status: 503 })),
        vi.fn().mockRejectedValue(new TypeError("fetch failed")),
      ]) {
        const res = await call({ sessionId: "sid-1" }, down);
        expect(res.status).toBe(503);
        expect(await res.json()).toMatchObject({ code: "sign_in_unavailable" });
      }
      expect(service).not.toHaveBeenCalled();
      expect(log).toHaveBeenCalledTimes(2);
      expect(JSON.stringify(log.mock.calls)).not.toContain("sid-1");
    } finally {
      service.mockRestore();
      log.mockRestore();
    }
  });

  it("answers 401 without calling the service when the session has ended", async () => {
    const service = vi.spyOn(globalThis, "fetch");
    try {
      const ended = vi
        .fn()
        .mockResolvedValue(new Response(null, { status: 401 }));
      const res = await call({ sessionId: "sid-1" }, ended);
      expect(res.status).toBe(401);
      expect(await res.json()).toMatchObject({ code: "unauthorized" });
      expect(service).not.toHaveBeenCalled();
    } finally {
      service.mockRestore();
    }
  });
});

describe("what the API proxy sends on", () => {
  let service: ReturnType<typeof vi.spyOn<typeof globalThis, "fetch">>;
  beforeEach(() => {
    service = vi
      .spyOn(globalThis, "fetch")
      .mockImplementation(async () => new Response("{}"));
  });
  afterEach(() => {
    vi.restoreAllMocks();
    provider.on = false;
  });

  const METHODS = { GET, POST, PUT, PATCH, DELETE };
  const send = (
    method: keyof typeof METHODS,
    {
      path = "api/plans",
      query = "",
      headers = {},
      body,
      locals = {},
      fetchFn = vi.fn(),
      clientAddress,
    }: {
      path?: string;
      query?: string;
      headers?: Record<string, string>;
      body?: string;
      locals?: object;
      fetchFn?: unknown;
      clientAddress?: string;
    } = {},
  ) => {
    const url = new URL(`http://localhost/api/proxy/${path}${query}`);
    return METHODS[method]({
      url,
      params: { path },
      locals: { sessionId: null, oidc: null, ...locals },
      request: new Request(url, { method, headers, body }),
      fetch: fetchFn,
      ...(clientAddress !== undefined
        ? { getClientAddress: () => clientAddress }
        : {}),
    } as never) as Promise<Response>;
  };
  const authed = (fetchFn?: unknown) => ({
    locals: { sessionId: "sid-1" },
    fetchFn: fetchFn ?? token("from-the-session"),
  });
  const sent = () => {
    const [to, init] = service.mock.calls[0]!;
    return { to: String(to), init: init!, headers: init!.headers as Headers };
  };
  const token = (value: string) =>
    vi.fn().mockResolvedValue(Response.json({ token: value }));

  it("the session's token, and never the browser's own", async () => {
    const authService = token("from-the-session");
    await send("GET", {
      query: "?limit=5&kind=Project",
      headers: {
        authorization: "Bearer from-the-browser",
        "if-none-match": '"e"',
      },
      locals: { sessionId: "sid-1" },
      fetchFn: authService,
    });
    const { to, init, headers } = sent();
    expect(to).toBe(
      `${PROJECT_PORTFOLIO_MANAGEMENT_API_URL}/api/plans?limit=5&kind=Project`,
    );
    expect(headers.get("authorization")).toBe("Bearer from-the-session");
    expect(headers.get("accepts-version")).toBe("1.0");
    expect(headers.get("if-none-match")).toBe('"e"');
    expect(init.body).toBeUndefined();
    expect(init.redirect).toBe("manual");
    expect(init.signal).toBeInstanceOf(AbortSignal);
    // SvelteKit's fetch would add the browser's cookie and the app's origin (RE-26), so it asks for the token only.
    expect(authService).toHaveBeenCalledOnce();
    expect(String(authService.mock.calls[0]![0])).toMatch(
      new RegExp(`^${AUTH_API_URL}/api/auth/`),
    );
  });

  it("answers 401 when nobody is signed in, whatever the browser sends, and replaces forwarding headers", async () => {
    const res = await send("GET", {
      headers: {
        authorization: "Bearer mine",
        "x-forwarded-for": "198.51.100.1",
      },
      clientAddress: "203.0.113.9",
    });
    expect(res.status).toBe(401);
    expect(service).not.toHaveBeenCalled();

    await send("GET", {
      path: "api/feeds/calendar.ics",
      query: "?token=abc",
      headers: {
        authorization: "Bearer mine",
        "x-forwarded-for": "198.51.100.1",
        "x-real-ip": "198.51.100.2",
        forwarded: "for=198.51.100.3",
      },
      clientAddress: "203.0.113.9",
    });
    const { headers } = sent();
    expect(headers.get("authorization")).toBeNull();
    expect(headers.get("x-forwarded-for")).toBe("203.0.113.9");
    expect(headers.get("x-real-ip")).toBeNull();
    expect(headers.get("forwarded")).toBeNull();
  });

  it("forwards anonymous GET requests for public roadmaps without a bearer", async () => {
    await send("GET", {
      path: "api/public/roadmaps/example",
      headers: { authorization: "Bearer mine" },
    });
    expect(sent().headers.get("authorization")).toBeNull();
  });

  it("the provider's token for a sign-in with it, and 503 when that cannot be had", async () => {
    provider.on = true;
    const signIn = (seconds: number) =>
      sessions().createSession({
        accessToken: `access-${seconds}`,
        refreshToken: "refresh",
        expiresInSeconds: seconds,
        sessionSeconds: 3600,
        claims: { sub: "user-1", name: "Alice" } as never,
      });
    await send("GET", { locals: { oidc: await signIn(600) } });
    expect(sent().headers.get("authorization")).toBe("Bearer access-600");

    service.mockClear();
    vi.spyOn(console, "error").mockImplementation(() => {});
    const res = await send("GET", {
      locals: { oidc: await signIn(-1) },
      fetchFn: vi.fn().mockRejectedValue(new TypeError("fetch failed")),
    });
    expect(res.status).toBe(503);
    expect(await res.json()).toMatchObject({ code: "sign_in_unavailable" });
    expect(service).not.toHaveBeenCalled();
  });

  it("the magic-link session's token when a browser holds both kinds of session", async () => {
    provider.on = true;
    const oidc = { id: "x", accessToken: "from-the-provider" };
    await send("GET", {
      locals: { sessionId: "sid-1", oidc },
      fetchFn: token("from-the-session"),
    });
    expect(sent().headers.get("authorization")).toBe("Bearer from-the-session");
  });

  it("answers 401 when the provider has ended the sign-in without calling the service", async () => {
    provider.on = true;
    const over = await sessions().createSession({
      accessToken: "access",
      expiresInSeconds: -1,
      sessionSeconds: 3600,
      claims: { sub: "user-1" } as never,
    });
    const res = await send("GET", { locals: { oidc: over } });
    expect(res.status).toBe(401);
    expect(service).not.toHaveBeenCalled();
    expect(await sessions().get(over.id)).toBeNull();
  });

  it("the body of a write, as it came", async () => {
    await send("POST", {
      headers: { origin: "http://localhost", "content-type": "text/csv" },
      body: "name\nŴyn",
      ...authed(),
    });
    const { init, headers } = sent();
    expect(new TextDecoder().decode(init.body as Uint8Array)).toBe("name\nŴyn");
    expect(headers.get("content-type")).toBe("text/csv");
    expect(headers.get("origin")).toBeNull();
  });

  it("nothing for a write from another site, nor for a path that is not the API's", async () => {
    const authService = token("t");
    for (const method of ["POST", "PUT", "PATCH", "DELETE"] as const) {
      const crossSite = await send(method, {
        headers: { origin: "https://evil.example" },
        body: "{}",
        locals: { sessionId: "sid-1" },
        fetchFn: authService,
      });
      expect(crossSite.status, method).toBe(403);
      expect(await crossSite.json()).toMatchObject({ code: "forbidden" });
    }
    for (const path of ["metrics.prom", "api/../metrics.prom"]) {
      const other = await send("GET", {
        path,
        locals: { sessionId: "sid-1" },
        fetchFn: authService,
      });
      expect(other.status, path).toBe(404);
    }
    expect(authService).not.toHaveBeenCalled();
    expect(service).not.toHaveBeenCalled();
  });

  it("nothing of a body that is too large", async () => {
    const res = await send("POST", {
      headers: { "content-length": String(32 * 1024 * 1024 + 1) },
      body: "{}",
      ...authed(),
    });
    expect(res.status).toBe(413);
    expect(await res.json()).toMatchObject({ code: "payload_too_large" });
    expect(service).not.toHaveBeenCalled();
  });

  it("and gives back the service's answer, without a cookie of its own", async () => {
    service.mockResolvedValue(
      new Response("[1]", {
        status: 206,
        headers: {
          etag: '"7"',
          link: '</api/plans?cursor=x>; rel="next"',
          "set-cookie": "a=b",
          "x-internal": "secret",
        },
      }),
    );
    const res = await send("GET", authed());
    expect(res.status).toBe(206);
    expect(await res.text()).toBe("[1]");
    expect(res.headers.get("etag")).toBe('"7"');
    expect(res.headers.get("link")).toContain("cursor=x");
    expect(res.headers.get("set-cookie")).toBeNull();
    expect(res.headers.get("x-internal")).toBeNull();
  });

  it("says that the service cannot be reached, rather than fail", async () => {
    service.mockRejectedValue(new TypeError("fetch failed"));
    const res = await send("GET", authed());
    expect(res.status).toBe(502);
    expect(await res.json()).toMatchObject({ code: "bad_gateway" });
  });
});
