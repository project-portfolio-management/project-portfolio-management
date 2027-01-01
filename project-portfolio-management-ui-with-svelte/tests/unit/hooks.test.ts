import { describe, it, expect, vi } from "vitest";
import { sessions } from "../../src/lib/server/session-store-instance";
import { handle, negotiateLocale } from "../../src/hooks.server";
import { reroute } from "../../src/hooks";
import { cookiesFor } from "../../src/lib/server/cookie-config";

function jar(initial: Record<string, string> = {}) {
  const store = { ...initial };
  return {
    store,
    get: (k: string) => store[k],
    set: (k: string, v: string) => {
      store[k] = v;
    },
  };
}

type Outcome =
  | { status: number; location: string }
  | { html: string; locals: Record<string, unknown> };

async function run(
  path: string,
  opts: {
    method?: string;
    cookies?: Record<string, string>;
    lang?: string;
  } = {},
): Promise<Outcome> {
  const url = new URL(`http://localhost${path}`);
  const cookies = jar(opts.cookies);
  const locals: Record<string, unknown> = {};
  const event = {
    url,
    locals,
    cookies,
    request: new Request(url, {
      method: opts.method ?? "GET",
      headers: opts.lang ? { "accept-language": opts.lang } : {},
    }),
  };
  try {
    const res = await handle({
      event,
      resolve: async (
        _e: unknown,
        o: {
          transformPageChunk?: (c: { html: string; done: boolean }) => string;
        },
      ) => {
        const html = o.transformPageChunk?.({
          html: '<html lang="%lang%" dir="%dir%">',
          done: true,
        });
        return new Response(html);
      },
    } as never);
    return { html: await res.text(), locals };
  } catch (e) {
    const r = e as { status?: number; location?: string };
    if (r.status && r.location)
      return { status: r.status, location: r.location };
    throw e;
  }
}

describe("reroute", () => {
  const route = (p: string) =>
    reroute({ url: new URL(`http://x${p}`) } as never);
  it("strips a supported locale prefix", async () => {
    expect(await route("/cy-001/plans/1")).toBe("/plans/1");
    expect(await route("/en-001")).toBe("/");
    expect(await route("/en-001/")).toBe("/");
  });
  it("leaves everything else to the router", async () => {
    expect(await route("/plans")).toBeUndefined();
    expect(await route("/en/plans")).toBeUndefined();
    expect(await route("/api/x")).toBeUndefined();
  });
});

describe("negotiateLocale", () => {
  it("prefers the remembered locale, then Accept-Language, then English", () => {
    expect(negotiateLocale(jar({ locale: "cy-001" }), "de")).toBe("cy-001");
    expect(negotiateLocale(jar(), "fr-CA,fr;q=0.9")).toBe("fr-001");
    expect(negotiateLocale(jar({ locale: "junk" }), "es")).toBe("es-001");
    expect(negotiateLocale(jar(), null)).toBe("en-001");
  });
});

describe("handle", () => {
  it("sets the security headers even on a response whose headers are immutable (CQ-19)", async () => {
    const url = new URL("http://localhost/api/proxy/x");
    const passedThrough = Response.redirect("http://localhost/elsewhere", 302);
    expect(() => passedThrough.headers.set("x-probe", "1")).toThrow();
    const res = await handle({
      event: { url, locals: {}, cookies: jar(), request: new Request(url) },
      resolve: async () => passedThrough,
    } as never);
    expect(res.status).toBe(302);
    expect(res.headers.get("location")).toBe("http://localhost/elsewhere");
    expect(res.headers.get("x-content-type-options")).toBe("nosniff");
  });

  it("does not forward a two-letter prefix to its -001 locale: it is an ordinary bare path", async () => {
    expect(await run("/en/plans?x=1")).toEqual({
      status: 302,
      location: "/en-001/en/plans?x=1",
    });
    expect(await run("/cy", { cookies: { locale: "de-de" } })).toEqual({
      status: 302,
      location: "/de-de/cy",
    });
  });

  it("gives a bare URL a locale prefix from the cookie or Accept-Language", async () => {
    expect(await run("/plans", { cookies: { locale: "cy-001" } })).toEqual({
      status: 302,
      location: "/cy-001/plans",
    });
    expect(await run("/verify?token=abc", { lang: "fr" })).toEqual({
      status: 302,
      location: "/fr-001/verify?token=abc",
    });
    expect(await run("/")).toEqual({ status: 302, location: "/en-001" });
  });

  it("does not redirect a bare non-GET (a form post keeps working)", async () => {
    const out = await run("/signin", { method: "POST" });
    expect("status" in out).toBe(false);
  });

  it("does not take an unreachable session store for signed out (PR-10)", async () => {
    const get = vi
      .spyOn(sessions(), "get")
      .mockRejectedValue(new Error("Redis is away"));
    try {
      const r = await run("/en-001/plans");
      if (!("locals" in r)) throw new Error("expected a page");
      expect(r.locals).toMatchObject({ oidc: null, oidcUnavailable: true });
    } finally {
      get.mockRestore();
    }
    const r = await run("/en-001/plans");
    if (!("locals" in r)) throw new Error("expected a page");
    expect(r.locals.oidcUnavailable).toBeUndefined();
  });

  it("sends a person whose session sat idle to the sign-in page, and only for a page they asked for (RG-2)", async () => {
    const idle = vi.spyOn(sessions(), "endedIdle").mockResolvedValue(true);
    const names = cookiesFor(new URL("http://localhost/"));
    const visit = async (path: string, dest: string) => {
      const url = new URL(`http://localhost${path}`);
      const gone: string[] = [];
      const cookies = {
        ...jar({ [names.oidc]: "sid", locale: "cy-001" }),
        delete: (name: string) => gone.push(name),
      };
      const headers = { "sec-fetch-dest": dest };
      const went = await Promise.resolve(
        handle({
          event: {
            url,
            locals: {},
            cookies,
            request: new Request(url, { headers }),
          },
          resolve: async () => new Response("page"),
        } as never),
      ).then(
        () => null,
        (e: { location?: string }) => e.location,
      );
      return { went, gone };
    };
    try {
      expect(await visit("/cy-001/plans", "document")).toEqual({
        went: "/cy-001/signin?error=oidc_idle",
        gone: [names.oidc],
      });
      // A call of a page's script, and the sign-in page itself, are answered as signed out.
      for (const [path, dest] of [
        ["/cy-001/plans", "empty"],
        ["/api/proxy/api/plans", "empty"],
        ["/api/proxy/api/plans", "document"],
        ["/cy-001/signin", "document"],
      ] as const)
        expect(await visit(path, dest), path).toEqual({
          went: null,
          gone: [names.oidc],
        });
      expect(idle).toHaveBeenCalledWith("sid");
    } finally {
      idle.mockRestore();
    }
  });

  it("keeps the remembered locale from page scripts (AU-279)", async () => {
    const url = new URL("http://localhost/ar-001/plans");
    const set = vi.fn();
    await handle({
      event: {
        url,
        locals: {},
        cookies: { get: () => undefined, set },
        request: new Request(url),
      },
      resolve: async () => new Response(""),
    } as never);
    expect(set).toHaveBeenCalledWith(
      "locale",
      "ar-001",
      expect.objectContaining({ httpOnly: true }),
    );
  });

  it("never localizes the API, framework or static paths", async () => {
    for (const p of [
      "/api/proxy/x",
      "/_app/immutable/a.js",
      "/assets/a.css",
      "/robots.txt",
    ]) {
      const out = await run(p);
      expect("status" in out, p).toBe(false);
    }
  });

  it("serves a locale URL, remembers it, and sets lang and dir", async () => {
    const out = (await run("/ar-001/plans")) as {
      html: string;
      locals: Record<string, unknown>;
    };
    expect(out.locals.locale).toBe("ar-001");
    expect(out.html).toBe('<html lang="ar-001" dir="rtl">');
    const en = (await run("/en-001/plans")) as { html: string };
    expect(en.html).toBe('<html lang="en-001" dir="ltr">');
  });
});
