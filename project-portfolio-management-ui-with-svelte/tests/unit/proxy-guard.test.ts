import { describe, it, expect } from "vitest";
import {
  allowedProxyPath,
  allowsAnonymousProxy,
  crossSiteRefusal,
  forwardedRequestHeaders,
  readBoundedBody,
} from "../../src/lib/server/proxy-guard";

const APP = "https://ppm.example.org";

describe("forwardedRequestHeaders (CQ-5)", () => {
  it("never forwards the browser's bearer, cookie or hop-by-hop headers", () => {
    const out = forwardedRequestHeaders(
      new Headers({
        Authorization: "Bearer chosen-by-a-script",
        Cookie: "__Host-mxi_session=x",
        Host: "ppm.example.org",
        Connection: "keep-alive",
        "Content-Length": "2",
        "Content-Type": "application/json",
        "Idempotency-Key": "k1",
      }),
    );
    expect(out.get("authorization")).toBeNull();
    expect(out.get("cookie")).toBeNull();
    expect(out.get("host")).toBeNull();
    expect(out.get("connection")).toBeNull();
    expect(out.get("content-length")).toBeNull();
    expect(out.get("content-type")).toBe("application/json");
    expect(out.get("idempotency-key")).toBe("k1");
  });

  it("drops client-supplied forwarding headers", () => {
    const out = forwardedRequestHeaders(
      new Headers({
        "X-Forwarded-For": "198.51.100.1",
        Forwarded: "for=198.51.100.1",
        "X-Real-IP": "198.51.100.1",
        Accept: "application/json",
      }),
    );
    expect(out.get("x-forwarded-for")).toBeNull();
    expect(out.get("forwarded")).toBeNull();
    expect(out.get("x-real-ip")).toBeNull();
    expect(out.get("accept")).toBe("application/json");
  });

  it("does not pass on where the browser's request came from, which the proxy has judged", () => {
    const out = forwardedRequestHeaders(
      new Headers({
        Origin: APP,
        Referer: `${APP}/en-001/plans/new`,
        "Sec-Fetch-Site": "same-origin",
        "Sec-Fetch-Mode": "cors",
        "Sec-Fetch-Dest": "empty",
        "Sec-Fetch-User": "?1",
        Accept: "application/json",
      }),
    );
    for (const h of [
      "origin",
      "referer",
      "sec-fetch-site",
      "sec-fetch-mode",
      "sec-fetch-dest",
      "sec-fetch-user",
    ])
      expect(out.get(h)).toBeNull();
    expect(out.get("accept")).toBe("application/json");
  });
});

describe("crossSiteRefusal (CQ-5)", () => {
  it("lets every read through, whatever its origin", () => {
    for (const m of ["GET", "HEAD", "OPTIONS", "get"]) {
      expect(
        crossSiteRefusal(
          m,
          new Headers({ Origin: "https://evil.example" }),
          APP,
        ),
      ).toBeNull();
    }
  });

  it("lets a same-origin write through", () => {
    expect(
      crossSiteRefusal("POST", new Headers({ Origin: APP }), APP),
    ).toBeNull();
    expect(
      crossSiteRefusal(
        "DELETE",
        new Headers({ "Sec-Fetch-Site": "same-origin" }),
        APP,
      ),
    ).toBeNull();
  });

  it("refuses a write from another origin", () => {
    for (const m of ["POST", "PUT", "PATCH", "DELETE"]) {
      expect(
        crossSiteRefusal(
          m,
          new Headers({ Origin: "https://evil.example" }),
          APP,
        ),
      ).toMatch(/Origin/);
    }
    // Same host, other scheme or port, is another origin.
    expect(
      crossSiteRefusal(
        "POST",
        new Headers({ Origin: "http://ppm.example.org" }),
        APP,
      ),
    ).not.toBeNull();
    expect(
      crossSiteRefusal("POST", new Headers({ Origin: "null" }), APP),
    ).not.toBeNull();
  });

  it("falls back to Sec-Fetch-Site when there is no Origin", () => {
    expect(
      crossSiteRefusal(
        "POST",
        new Headers({ "Sec-Fetch-Site": "cross-site" }),
        APP,
      ),
    ).toMatch(/cross-site/);
    expect(
      crossSiteRefusal(
        "POST",
        new Headers({ "Sec-Fetch-Site": "same-site" }),
        APP,
      ),
    ).not.toBeNull();
    expect(
      crossSiteRefusal("POST", new Headers({ "Sec-Fetch-Site": "none" }), APP),
    ).toBeNull();
  });

  it("lets a write with neither header through (not a browser on another site)", () => {
    expect(crossSiteRefusal("POST", new Headers(), APP)).toBeNull();
  });

  it("checks Referer origin when Origin and Sec-Fetch-Site are absent", () => {
    expect(
      crossSiteRefusal("POST", new Headers({ Referer: `${APP}/plans` }), APP),
    ).toBeNull();
    expect(
      crossSiteRefusal(
        "POST",
        new Headers({ Referer: "https://evil.example/x" }),
        APP,
      ),
    ).toMatch(/Referer/);
    expect(
      crossSiteRefusal("POST", new Headers({ Referer: "not a url" }), APP),
    ).toMatch(/invalid Referer/);
  });
});

describe("allowedProxyPath", () => {
  it("allows /api/... paths and refuses internal, traversal, or malformed paths", () => {
    expect(allowedProxyPath("api")).toBe(true);
    expect(allowedProxyPath("api/plans")).toBe(true);
    expect(allowedProxyPath("api/plans/123/tasks")).toBe(true);
    expect(allowedProxyPath("api/.")).toBe(false);
    expect(allowedProxyPath("api/plans\tfoo")).toBe(false);
    expect(allowedProxyPath("api/plans\x7ffoo")).toBe(false);
    expect(allowedProxyPath("_health/ready")).toBe(false);
    expect(allowedProxyPath("metrics.prom")).toBe(false);
    expect(allowedProxyPath("api/../metrics.prom")).toBe(false);
    expect(allowedProxyPath("api/%2e%2e/_health/live")).toBe(false);
    expect(allowedProxyPath("api/.%09./_health/live")).toBe(false);
    expect(allowedProxyPath("api/plans%09foo")).toBe(false);
    expect(allowedProxyPath("api/plans\\tasks")).toBe(false);
    expect(allowedProxyPath("api/plans%5ctasks")).toBe(false);
    expect(allowedProxyPath("api/%ZZ")).toBe(false);
    expect(allowedProxyPath("")).toBe(false);
  });
});

describe("allowsAnonymousProxy", () => {
  it("permits only GET/HEAD to public roadmaps and token-bearing feeds", () => {
    expect(
      allowsAnonymousProxy("GET", "api/public/roadmaps", new URLSearchParams()),
    ).toBe(true);
    expect(
      allowsAnonymousProxy(
        "HEAD",
        "api/public/roadmaps/example",
        new URLSearchParams(),
      ),
    ).toBe(true);
    expect(
      allowsAnonymousProxy(
        "GET",
        "api/feeds/calendar.ics",
        new URLSearchParams("token=abc"),
      ),
    ).toBe(true);
    expect(
      allowsAnonymousProxy(
        "GET",
        "api/feeds/calendar.ics",
        new URLSearchParams(),
      ),
    ).toBe(false);
    expect(
      allowsAnonymousProxy(
        "GET",
        "api/feeds/calendar.ics",
        new URLSearchParams("token=%20%20"),
      ),
    ).toBe(false);
    expect(
      allowsAnonymousProxy(
        "POST",
        "api/public/roadmaps",
        new URLSearchParams(),
      ),
    ).toBe(false);
    expect(
      allowsAnonymousProxy("GET", "api/plans", new URLSearchParams()),
    ).toBe(false);
  });
});

describe("readBoundedBody", () => {
  it("reads bodies within the limit", async () => {
    const req = new Request(`${APP}/api/proxy/api/plans`, {
      method: "POST",
      body: "hello",
    });
    const out = await readBoundedBody(req, 10);
    expect(out).not.toBeNull();
    expect(new TextDecoder().decode(out!)).toBe("hello");
  });

  it("rejects oversized Content-Length before reading the body", async () => {
    const req = new Request(`${APP}/api/proxy/api/plans`, {
      method: "POST",
      headers: { "content-length": "100" },
      body: "hi",
    });
    expect(await readBoundedBody(req, 10)).toBeNull();
  });

  it("aborts a chunked stream without Content-Length as soon as the cap is exceeded", async () => {
    let pulled = 0;
    let cancelled = false;
    let released = false;
    const req = {
      headers: new Headers(),
      body: {
        getReader() {
          return {
            async read() {
              pulled += 1;
              return { done: false, value: new Uint8Array(6) };
            },
            async cancel() {
              cancelled = true;
            },
            releaseLock() {
              released = true;
            },
          };
        },
      },
    } as unknown as Request;
    expect(await readBoundedBody(req, 10)).toBeNull();
    expect(cancelled).toBe(true);
    expect(released).toBe(true);
    expect(pulled).toBe(2);
  });

  it("falls back to arrayBuffer when request.body is null, enforcing maxBytes", async () => {
    const small = {
      headers: new Headers(),
      body: null,
      async arrayBuffer() {
        return new TextEncoder().encode("ok").buffer;
      },
    } as unknown as Request;
    const out = await readBoundedBody(small, 5);
    expect(out).not.toBeNull();
    expect(new TextDecoder().decode(out!)).toBe("ok");

    const big = {
      headers: new Headers(),
      body: null,
      async arrayBuffer() {
        return new TextEncoder().encode("too-large").buffer;
      },
    } as unknown as Request;
    expect(await readBoundedBody(big, 5)).toBeNull();
  });

  it("skips empty undefined chunks in a stream and concatenates the rest", async () => {
    const steps: { done: boolean; value?: Uint8Array }[] = [
      { done: false, value: undefined },
      { done: false, value: new TextEncoder().encode("ab") },
      { done: false, value: new TextEncoder().encode("cd") },
      { done: true },
    ];
    let i = 0;
    const req = {
      headers: new Headers(),
      body: {
        getReader() {
          return {
            async read() {
              return steps[i++]!;
            },
            async cancel() {},
            releaseLock() {},
          };
        },
      },
    } as unknown as Request;
    const out = await readBoundedBody(req, 10);
    expect(new TextDecoder().decode(out!)).toBe("abcd");
  });
});
