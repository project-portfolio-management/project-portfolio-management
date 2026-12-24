// @vitest-environment node
// A service that accepts a connection and never answers does not keep a person waiting past the limit (AU-177). The server
// is a real one, and the garbage collector runs all the while: SvelteKit's fetch passes on `new Request(url, init)`, and Node
// holds the signal of such a request so weakly that a limit kept only by the signal is lost when it runs.
import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import type { OidcConfig, ProviderMetadata } from "../../src/lib/server/oidc";

/** How SvelteKit's `event.fetch` calls an address outside the app (`runtime/server/fetch.js`). */
const kitFetch: typeof fetch = (input, init) => fetch(new Request(input, init));

let server: Server;
let collecting: ReturnType<typeof setInterval>;
let url = "";

beforeAll(async () => {
  setFlagsFromString("--expose-gc");
  const collect = runInNewContext("gc") as () => void;
  collecting = setInterval(collect, 50);
  server = createServer(() => {});
  await new Promise<void>((ready) => server.listen(0, "127.0.0.1", ready));
  url = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
  vi.doMock("../../src/lib/server/config", () => ({ AUTH_API_URL: url }));
});

afterAll(() => {
  clearInterval(collecting);
  server.closeAllConnections();
  server.close();
  vi.doUnmock("../../src/lib/server/config");
});

/** Milliseconds until `call` gives up; `null` when it has not done so 3 seconds past `limit`. */
async function givesUpAfter(
  call: () => Promise<unknown>,
  limit: number,
): Promise<number | null> {
  const began = performance.now();
  let late: ReturnType<typeof setTimeout> | undefined;
  const never = new Promise<null>((done) => {
    late = setTimeout(() => done(null), limit + 3_000);
  });
  const gaveUp = call().then(
    () => {
      throw new Error("it was answered");
    },
    () => performance.now() - began,
  );
  try {
    return await Promise.race([gaveUp, never]);
  } finally {
    clearTimeout(late);
  }
}

describe("a service that never answers", () => {
  it("is given up on in time, however often the garbage collector runs", async () => {
    const auth = await import("../../src/lib/server/auth");
    const oidc = await import("../../src/lib/server/oidc");
    const meta = {
      token_endpoint: `${url}/token`,
      jwks_uri: `${url}/keys`,
    } as ProviderMetadata;
    const cfg = { clientId: "app" } as OidcConfig;
    const calls: [string, number, () => Promise<unknown>][] = [
      ["who is signed in", 5_000, () => auth.currentUser(kitFetch, "sid")],
      ["a token", 5_000, () => auth.exchangeToken(kitFetch, "sid")],
      [
        "asking for a link",
        15_000,
        () =>
          auth.requestMagicLink(kitFetch, "a@example.test", "http://localhost"),
      ],
      // The link works once, so a slow answer is worth waiting for.
      ["using a link", 15_000, () => auth.verifyMagicLink(kitFetch, "once")],
      [
        "the provider's metadata",
        oidc.PROVIDER_TIMEOUT_MS,
        () => oidc.discover(kitFetch, url),
      ],
      [
        "the provider's signing keys",
        oidc.PROVIDER_TIMEOUT_MS,
        () => oidc.fetchJwks(kitFetch, meta),
      ],
      [
        "the provider's token",
        oidc.PROVIDER_TIMEOUT_MS,
        () => oidc.refreshTokens(kitFetch, meta, cfg, "refresh"),
      ],
    ];
    const waited = await Promise.all(
      calls.flatMap(([what, limit, call]) =>
        Array.from({ length: 5 }, async () => ({
          what,
          limit,
          ms: await givesUpAfter(call, limit),
        })),
      ),
    );
    const wrong = waited.filter(
      ({ ms, limit }) => ms === null || ms < limit - 100 || ms > limit + 2_000,
    );
    expect(wrong).toEqual([]);
  }, 30_000);
});
