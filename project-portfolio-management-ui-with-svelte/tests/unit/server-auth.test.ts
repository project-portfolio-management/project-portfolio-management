// Unit tests for the new `currentUser` BFF helper (T-28f, repo
// `tasks.md` EV-1): exchanges the session for a bearer, then calls
// `GET /api/auth/me`. Against a mocked fetch — no real auth service.
import { describe, expect, it, vi } from "vitest";
import {
  currentUser,
  exchangeToken,
  oidcLoginUrl,
  requestMagicLink,
  verifyMagicLink,
} from "../../src/lib/server/auth";

describe("currentUser", () => {
  it("returns null when the session->bearer exchange fails", async () => {
    const fetchFn = vi
      .fn()
      .mockResolvedValue(new Response(null, { status: 401 }));
    await expect(currentUser(fetchFn, "sid-1")).resolves.toBeNull();
  });

  it("returns null when /me itself fails after a successful exchange", async () => {
    const fetchFn = vi
      .fn()
      .mockResolvedValueOnce(
        new Response(JSON.stringify({ token: "bearer-1" }), { status: 200 }),
      )
      .mockResolvedValueOnce(new Response(null, { status: 401 }));
    await expect(currentUser(fetchFn, "sid-1")).resolves.toBeNull();
  });

  it("returns the current user's pid/name/email/attrs on success", async () => {
    const body = {
      pid: "pid-1",
      name: "Alice",
      email: "alice@example.test",
      attrs: { view: ["executive"] },
    };
    const fetchFn = vi
      .fn()
      .mockResolvedValueOnce(
        new Response(JSON.stringify({ token: "bearer-1" }), { status: 200 }),
      )
      .mockResolvedValueOnce(
        new Response(JSON.stringify(body), { status: 200 }),
      );
    await expect(currentUser(fetchFn, "sid-1")).resolves.toEqual(body);
  });

  it("calls /me with the exchanged bearer as an Authorization header", async () => {
    const fetchFn = vi
      .fn()
      .mockResolvedValueOnce(
        new Response(JSON.stringify({ token: "bearer-1" }), { status: 200 }),
      )
      .mockResolvedValueOnce(
        new Response(
          JSON.stringify({ pid: "p", name: "n", email: "e", attrs: {} }),
          { status: 200 },
        ),
      );
    await currentUser(fetchFn, "sid-1");
    expect(fetchFn).toHaveBeenLastCalledWith(
      expect.stringContaining("/api/auth/me"),
      expect.objectContaining({
        headers: { authorization: "Bearer bearer-1" },
      }),
    );
  });
});

// AU-177: a service that cannot answer has not said that the person is signed out.
describe("an authentication service that cannot answer", () => {
  const calls = {
    exchangeToken: (f: typeof fetch) => exchangeToken(f, "sid-1"),
    currentUser: (f: typeof fetch) => currentUser(f, "sid-1"),
    verifyMagicLink: (f: typeof fetch) => verifyMagicLink(f, "token-1"),
    requestMagicLink: (f: typeof fetch) =>
      requestMagicLink(f, "a@example.test", "https://ppm.example.test"),
  };
  for (const [name, call] of Object.entries(calls)) {
    for (const status of [500, 502, 503, 504, 408, 429]) {
      it(`${name}: ${status} is an outage`, async () => {
        const answer = vi.fn().mockResolvedValue(new Response("x", { status }));
        await expect(call(answer)).rejects.toMatchObject({
          name: "AuthUnavailable",
        });
      });
    }

    it(`${name}: no connection is an outage`, async () => {
      const refused = vi.fn().mockRejectedValue(new TypeError("fetch failed"));
      await expect(call(refused)).rejects.toMatchObject({
        name: "AuthUnavailable",
      });
    });

    it(`${name}: a service that never answers has a time limit, whatever the request does with its signal`, async () => {
      vi.useFakeTimers();
      try {
        const silent = vi.fn(() => new Promise<Response>(() => {}));
        const limit = name.endsWith("MagicLink") ? 15_000 : 5_000;
        let gaveUp: unknown;
        void call(silent as typeof fetch).catch((e: unknown) => {
          gaveUp = e;
        });
        await vi.advanceTimersByTimeAsync(limit - 1);
        expect(gaveUp).toBeUndefined();
        await vi.advanceTimersByTimeAsync(1);
        expect(gaveUp).toMatchObject({
          name: "AuthUnavailable",
          message: expect.stringContaining(`within ${limit / 1000} seconds`),
        });
        const answered = call(vi.fn().mockResolvedValue(new Response("{}")));
        await answered.catch(() => {});
        expect(vi.getTimerCount(), "the timer is cleared").toBe(0);
      } finally {
        vi.useRealTimers();
      }
    });
  }

  it("a fault after the exchange, and an answer that is not JSON or has no token, are outages too", async () => {
    const token = () => new Response(JSON.stringify({ token: "bearer-1" }));
    for (const answers of [
      [token(), new Response(null, { status: 503 })],
      [token(), new Response("<html>")],
      [new Response("<html>")],
      [new Response("{}")],
    ]) {
      const fetchFn = vi.fn();
      for (const a of answers) fetchFn.mockResolvedValueOnce(a);
      await expect(currentUser(fetchFn, "sid-1")).rejects.toMatchObject({
        name: "AuthUnavailable",
      });
    }
  });

  it("a refusal is still a refusal", async () => {
    for (const status of [400, 401, 403, 404, 422]) {
      const no = () =>
        vi.fn().mockResolvedValue(new Response(null, { status }));
      await expect(calls.exchangeToken(no())).resolves.toBeNull();
      await expect(calls.requestMagicLink(no())).resolves.toBe(false);
      expect((await calls.verifyMagicLink(no())).status).toBe(status);
    }
  });
});

describe("oidcLoginUrl", () => {
  it("points at the auth service's /api/auth/oidc/login with an encoded return_url", () => {
    const url = oidcLoginUrl("https://ppm.example.test");
    expect(url).toContain("/api/auth/oidc/login?");
    expect(url).toContain("return_url=https%3A%2F%2Fppm.example.test");
    expect(new URL(url).searchParams.get("return_url")).toBe(
      "https://ppm.example.test",
    );
  });
});
