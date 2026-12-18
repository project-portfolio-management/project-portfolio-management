// Signing out clears this browser's cookies whatever the session store says (PR-10).

import { describe, expect, it, vi } from "vitest";
import { actions } from "../../src/routes/+page.server";
import { sessions } from "../../src/lib/server/session-store-instance";

async function signOut(locals: object) {
  const gone: string[] = [];
  const url = new URL("http://localhost/en-001?/signout");
  const done = actions.signout!({
    locals: { sessionId: null, oidc: null, locale: "en-001", ...locals },
    url,
    fetch,
    cookies: { delete: (name: string) => gone.push(name) },
  } as never);
  await expect(done).rejects.toMatchObject({ status: 303 });
  return gone;
}

describe("sign out", () => {
  it("clears the cookie while the session store is away", async () => {
    expect(await signOut({ oidcUnavailable: true })).toContainEqual(
      expect.stringContaining("oidc"),
    );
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
