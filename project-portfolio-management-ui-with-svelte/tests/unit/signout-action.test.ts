// Signing out clears this browser's cookies whatever the session store says (PR-10).

import { describe, expect, it, vi } from "vitest";
import { actions } from "../../src/routes/+page.server";
import { sessions } from "../../src/lib/server/session-store-instance";

const provider = vi.hoisted(() => ({ on: false }));
vi.mock("../../src/lib/server/config", async (original) => {
  const real = await original<typeof import("../../src/lib/server/config")>();
  return {
    ...real,
    oidcConfig: () =>
      provider.on
        ? { issuer: "https://idp.example", clientId: "ppm" }
        : real.oidcConfig(),
    oidcOptions: () => ({
      ...real.oidcOptions(),
      endProviderSession: provider.on,
    }),
  };
});

async function signOut(
  locals: object,
  fetchFn: unknown = fetch,
  location: unknown = "/en-001",
) {
  const gone: string[] = [];
  const url = new URL("http://localhost/en-001?/signout");
  const done = actions.signout!({
    locals: { sessionId: null, oidc: null, locale: "en-001", ...locals },
    url,
    fetch: fetchFn,
    cookies: { delete: (name: string) => gone.push(name) },
  } as never);
  await expect(done).rejects.toMatchObject({ status: 303, location });
  return gone;
}

describe("sign out", () => {
  it("clears the cookie while the session store is away", async () => {
    expect(await signOut({ oidcUnavailable: true })).toContainEqual(
      expect.stringContaining("oidc"),
    );
  });

  it("clears the cookies when the authentication service is away", async () => {
    const away = vi.fn().mockRejectedValue(new Error("ECONNREFUSED"));
    expect(await signOut({ sessionId: "s" }, away)).toHaveLength(2);
    expect(away.mock.calls[0]?.[1]?.signal).toBeInstanceOf(AbortSignal);
  });

  it("ends the provider's session also while the session store is away", async () => {
    provider.on = true;
    try {
      const meta = vi.fn(async () =>
        Response.json({
          issuer: "https://idp.example",
          authorization_endpoint: "https://idp.example/a",
          token_endpoint: "https://idp.example/t",
          jwks_uri: "https://idp.example/k",
          end_session_endpoint: "https://idp.example/out",
        }),
      );
      await signOut(
        { oidcUnavailable: true },
        meta,
        expect.stringMatching(/^https:\/\/idp\.example\/out\?.*client_id=ppm/),
      );
    } finally {
      provider.on = false;
    }
  });

  it("clears the cookie when the session cannot be deleted", async () => {
    const del = vi
      .spyOn(sessions(), "delete")
      .mockRejectedValue(new Error("Redis is away"));
    try {
      expect(await signOut({ oidc: { id: "x" } })).toContainEqual(
        expect.stringContaining("oidc"),
      );
      expect(del).toHaveBeenCalledOnce();
    } finally {
      del.mockRestore();
    }
  });
});
