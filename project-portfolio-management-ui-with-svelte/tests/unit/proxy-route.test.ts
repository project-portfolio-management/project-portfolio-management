// PR-10: the API proxy when nobody can say who is signed in. The service is not called.

import { describe, expect, it, vi } from "vitest";
import { POST } from "../../src/routes/api/proxy/[...path]/+server";

const call = (locals: object) => {
  const url = new URL("http://localhost/api/proxy/api/plans");
  return POST({
    url,
    params: { path: "api/plans" },
    locals: { sessionId: null, oidc: null, ...locals },
    request: new Request(url, { method: "POST", body: "{}" }),
    fetch,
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
});
