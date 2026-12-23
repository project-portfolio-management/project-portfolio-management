// AU-177: what a page says when the authentication service, or the session store, cannot say who is signed in.
import { describe, expect, it, vi } from "vitest";
import { load as layoutLoad } from "../../src/routes/+layout.server";
import { actions } from "../../src/routes/signin/+page.server";
import { ApiError } from "../../src/lib/api/client";
import { errorReason, errorText } from "../../src/lib/error-text";

const session = async (locals: object, fetchFn: typeof fetch) => {
  const log = vi.spyOn(console, "error").mockImplementation(() => {});
  try {
    return (await layoutLoad({
      locals: { sessionId: null, oidc: null, ...locals },
      fetch: fetchFn,
      depends: () => {},
    } as never)) as Record<string, unknown>;
  } finally {
    log.mockRestore();
  }
};
const answers = (status: number) =>
  vi.fn().mockResolvedValue(new Response(null, { status }));

describe("the layout", () => {
  it("shows the page, says that sign-in is unavailable, and keeps the way to sign out", async () => {
    for (const down of [
      answers(503),
      vi.fn().mockRejectedValue(new TypeError("fetch failed")),
    ]) {
      expect(await session({ sessionId: "sid-1" }, down)).toMatchObject({
        signedIn: true,
        signInUnavailable: true,
        view: null,
        landingRoute: "/plans",
      });
    }
  });

  it("says so too when the session store is away, which cannot tell whether there is a session", async () => {
    expect(
      await session({ oidcUnavailable: true }, answers(500)),
    ).toMatchObject({ signedIn: false, signInUnavailable: true });
  });

  it("says nothing when the service has decided, or nobody is signed in", async () => {
    expect(
      await session({ sessionId: "sid-1" }, answers(401)),
    ).not.toHaveProperty("signInUnavailable");
    const asked = answers(500);
    expect(await session({}, asked)).not.toHaveProperty("signInUnavailable");
    expect(asked).not.toHaveBeenCalled();
  });
});

describe("the sign-in form", () => {
  const send = (fetchFn: typeof fetch) => {
    const url = new URL("http://localhost/signin");
    return actions.default!({
      request: new Request(url, {
        method: "POST",
        body: new URLSearchParams({ email: "a@example.test" }),
      }),
      fetch: fetchFn,
      url,
      cookies: {},
      locals: {},
    } as never);
  };

  it("tells an outage from a refusal", async () => {
    expect(await send(answers(503))).toEqual({
      sent: false,
      error: "unavailable",
    });
    expect(
      await send(vi.fn().mockRejectedValue(new TypeError("fetch failed"))),
    ).toEqual({ sent: false, error: "unavailable" });
    expect(await send(answers(429))).toEqual({
      sent: false,
      error: "too-many",
    });
    expect(await send(answers(422))).toEqual({ sent: false, error: "failed" });
    expect(await send(answers(200))).toEqual({ sent: true, error: null });
  });
});

describe("a page's own request", () => {
  it("that nobody could check says that sign-in is unavailable, not that the service had a problem", () => {
    const words = "Sign-in is unavailable just now";
    const err = new ApiError(503, "x", { code: "sign_in_unavailable" });
    expect(errorText(err, "ppm.common.actionFailed")).toContain(words);
    expect(errorReason(err)).toContain(words);
    const other = new ApiError(503, "x", { code: "service_unavailable" });
    expect(errorText(other, "ppm.common.actionFailed")).not.toContain(words);
    expect(errorReason(other)).not.toContain(words);
  });
});
