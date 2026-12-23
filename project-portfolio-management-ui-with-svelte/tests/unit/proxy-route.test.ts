// PR-10, AU-177: the API proxy when nobody can say who is signed in. The service is not called.

import { describe, expect, it, vi } from "vitest";
import { POST } from "../../src/routes/api/proxy/[...path]/+server";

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

  it("asks the service without a token when the session has ended, so that it answers 401", async () => {
    const service = vi
      .spyOn(globalThis, "fetch")
      .mockResolvedValue(new Response("{}", { status: 401 }));
    try {
      const ended = vi
        .fn()
        .mockResolvedValue(new Response(null, { status: 401 }));
      const res = await call({ sessionId: "sid-1" }, ended);
      expect(res.status).toBe(401);
      const sent = service.mock.calls[0]?.[1]?.headers as Headers;
      expect(sent.get("authorization")).toBeNull();
    } finally {
      service.mockRestore();
    }
  });
});
