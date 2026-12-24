// Unit tests for the /verify BFF load function, run directly (no browser,
// no server) — SvelteKit server `load` functions are plain async
// functions, so this is the cheapest way to pin the error-branch
// behaviour without standing up a whole Playwright + stub-auth-server
// harness. See `+page.server.ts`'s own comment for the bug this pins.
import { describe, expect, it, vi } from "vitest";
import { load } from "../../src/routes/verify/+page.server";
import { AUTH_API_URL } from "../../src/lib/server/config";
import { cookiesFor } from "../../src/lib/server/cookie-config";

// `cookies.set` is never called on any of these error branches (it only
// runs after a successful upstream response), so a no-op stub is enough.
const cookies = { set: vi.fn() } as unknown as Parameters<
  typeof load
>[0]["cookies"];

describe("verify load", () => {
  it("returns missingToken when no token is present", async () => {
    const result = await load({
      url: new URL("http://localhost/verify"),
      fetch: vi.fn(),
      cookies,
    } as unknown as Parameters<typeof load>[0]);
    expect(result).toEqual({ error: "missingToken", title: "Sign-in link" });
  });

  // Pins the fix: a network-level failure (fetch rejects) must not
  // propagate out of `load` — it must resolve to a friendly error
  // state instead.
  it("returns serviceUnavailable when the upstream fetch rejects", async () => {
    const result = await load({
      url: new URL("http://localhost/verify?token=abc"),
      fetch: vi.fn().mockRejectedValue(new Error("fetch failed")),
      cookies,
    } as unknown as Parameters<typeof load>[0]);
    expect(result).toEqual({ error: "serviceUnavailable" });
  });

  // AU-177: a fault of the service says nothing about the link.
  it("returns serviceUnavailable when the upstream has a fault", async () => {
    const result = await load({
      url: new URL("http://localhost/verify?token=abc"),
      fetch: vi.fn().mockResolvedValue(new Response(null, { status: 503 })),
      cookies,
    } as unknown as Parameters<typeof load>[0]);
    expect(result).toEqual({ error: "serviceUnavailable" });
  });

  it("returns invalidToken when the upstream responds not-ok", async () => {
    const result = await load({
      url: new URL("http://localhost/verify?token=abc"),
      fetch: vi.fn().mockResolvedValue(new Response(null, { status: 401 })),
      cookies,
    } as unknown as Parameters<typeof load>[0]);
    expect(result).toEqual({ error: "invalidToken", title: "Sign-in link" });
  });

  const answered = (setCookie: string[]) => {
    const headers = new Headers();
    for (const line of setCookie) headers.append("set-cookie", line);
    return vi.fn().mockResolvedValue(new Response(null, { headers }));
  };

  it("keeps the session of a link that works in a cookie that scripts cannot read, and goes home", async () => {
    const set = vi.fn();
    const url = new URL("https://ppm.example/verify?token=a%2Fb");
    const fetchFn = answered([
      "other=1; Path=/",
      "__Host-mxi_session=sid-1; Path=/; Secure; HttpOnly",
    ]);
    await expect(
      load({
        url,
        fetch: fetchFn,
        cookies: { set },
        locals: { locale: "cy-001" },
      } as unknown as Parameters<typeof load>[0]),
    ).rejects.toMatchObject({ status: 303, location: "/cy-001" });
    // The token is one segment of the address, whatever is in it.
    expect(String(fetchFn.mock.calls[0]![0])).toMatch(
      new RegExp(`^${AUTH_API_URL}/api/auth/.*/a%2Fb$`),
    );
    expect(set).toHaveBeenCalledExactlyOnceWith(
      cookiesFor(url).session,
      "sid-1",
      expect.objectContaining({
        httpOnly: true,
        secure: true,
        sameSite: "lax",
        path: "/",
      }),
    );
  });

  it("returns noSession when the answer sets no session", async () => {
    const set = vi.fn();
    for (const lines of [[], ["__Host-mxi_session=; Path=/"], ["x=1"]]) {
      const result = await load({
        url: new URL("http://localhost/verify?token=abc"),
        fetch: answered(lines),
        cookies: { set },
      } as unknown as Parameters<typeof load>[0]);
      expect(result).toEqual({ error: "noSession", title: "Sign-in link" });
    }
    expect(set).not.toHaveBeenCalled();
  });
});
