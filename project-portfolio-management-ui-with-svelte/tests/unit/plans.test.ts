// Unit tests for PlanRepository. These pin the exact HTTP verb + URL each
// method emits (the repository is the single source of endpoint paths),
// via a fake fetch that records calls. There is one recursive collection,
// so every path is under `/api/plans`.
import { describe, it, expect, vi } from "vitest";
import { ApiClient } from "#lib/api/client.js";
import { PlanRepository, PLAN_LIST_PAGES } from "#lib/api/plans.js";
import type { Plan } from "#lib/api/types.js";

/** Capture the (method, url, body) the repository sends to the client. */
function spyClient() {
  const calls: Array<{ url: string; init: RequestInit }> = [];
  const fetchFn = vi.fn(
    async (url: string | URL | Request, init?: RequestInit) => {
      calls.push({ url: String(url), init: init ?? {} });
      return new Response("[]", {
        status: 200,
        headers: { "content-type": "application/json" },
      });
    },
  ) as unknown as typeof fetch;
  const repo = new PlanRepository(
    new ApiClient({ baseUrl: "http://svc.test", fetch: fetchFn }),
  );
  return { repo, calls };
}

const record: Plan = {
  kind: "Project",
  name: "Apollo platform migration",
};

describe("PlanRepository", () => {
  it("list() GETs the collection", async () => {
    const { repo, calls } = spyClient();
    await repo.list();
    expect(calls[0]?.init.method).toBe("GET");
    expect(calls[0]?.url).toBe("http://svc.test/api/plans?limit=500");
  });

  // AU-12: a selector built from the list must reach every plan, not the first page.
  it("list() follows the service's next links, and stops at its cap", async () => {
    let n = 0;
    const urls: string[] = [];
    const pages = (last: number) =>
      new PlanRepository(
        new ApiClient({
          baseUrl: "http://svc.test",
          fetch: (async (url: string | URL | Request) => {
            urls.push(String(url));
            n += 1;
            const headers: Record<string, string> = {
              "content-type": "application/json",
            };
            if (n < last)
              headers["link"] =
                `</api/plans?cursor=c${n}&limit=500>; rel="next"`;
            return new Response(
              JSON.stringify([{ pid: `p${n}`, name: `Plan ${n}` }]),
              { status: 200, headers },
            );
          }) as typeof fetch,
        }),
      );
    expect((await pages(3).list()).map((p) => p.pid)).toEqual([
      "p1",
      "p2",
      "p3",
    ]);
    expect(urls[1]).toBe("http://svc.test/api/plans?cursor=c1&limit=500");
    n = 0;
    expect((await pages(3).list()).incomplete).toBeUndefined();
    // Stopped at the cap, though its pages are short (hidden plans count towards the service's pages).
    n = 0;
    const capped = await pages(1000).list();
    expect(capped).toHaveLength(PLAN_LIST_PAGES);
    expect(capped.incomplete).toBe(true);
  });

  it("list() keeps what it read when a later page fails, and says it is incomplete", async () => {
    let n = 0;
    const repo = new PlanRepository(
      new ApiClient({
        baseUrl: "http://svc.test",
        fetch: (async () => {
          n += 1;
          // The service refuses a cursor past its furthest position.
          if (n > 1)
            return new Response('{"error":"offset_too_large"}', {
              status: 400,
              headers: { "content-type": "application/json" },
            });
          return new Response('[{"pid":"p1","name":"Plan 1"}]', {
            status: 200,
            headers: {
              "content-type": "application/json",
              link: '</api/plans?cursor=c1&limit=500>; rel="next"',
            },
          });
        }) as typeof fetch,
      }),
    );
    const got = await repo.list();
    expect(got.map((p) => p.pid)).toEqual(["p1"]);
    expect(got.incomplete).toBe(true);
  });

  it("list(parentRef) adds the roll-up query", async () => {
    const { repo, calls } = spyClient();
    await repo.list("port-1");
    expect(calls[0]?.url).toBe(
      "http://svc.test/api/plans?parent=port-1&limit=500",
    );
  });

  it("search() GETs the search endpoint with an encoded q", async () => {
    const { repo, calls } = spyClient();
    await repo.search("a b");
    expect(calls[0]?.url).toBe("http://svc.test/api/plans/search?q=a%20b");
  });

  it("get() GETs a single record by pid", async () => {
    const { repo, calls } = spyClient();
    await repo.get("p1");
    expect(calls[0]?.init.method).toBe("GET");
    expect(calls[0]?.url).toBe("http://svc.test/api/plans/p1");
  });

  it("get() URL-encodes the pid", async () => {
    const { repo, calls } = spyClient();
    await repo.get("a/b 1");
    expect(calls[0]?.url).toBe("http://svc.test/api/plans/a%2Fb%201");
  });

  it("create() POSTs the payload", async () => {
    const { repo, calls } = spyClient();
    await repo.create(record);
    expect(calls[0]?.init.method).toBe("POST");
    expect(calls[0]?.url).toBe("http://svc.test/api/plans");
    expect(calls[0]?.init.body).toBe(JSON.stringify(record));
  });

  it("update() PUTs to the pid path", async () => {
    const { repo, calls } = spyClient();
    await repo.update("p1", record);
    expect(calls[0]?.init.method).toBe("PUT");
    expect(calls[0]?.url).toBe("http://svc.test/api/plans/p1");
    expect(calls[0]?.init.body).toBe(JSON.stringify(record));
  });

  it("remove() DELETEs the pid path", async () => {
    const { repo, calls } = spyClient();
    await repo.remove("p1");
    expect(calls[0]?.init.method).toBe("DELETE");
    expect(calls[0]?.url).toBe("http://svc.test/api/plans/p1");
  });

  it("checkDuplicates() POSTs to check-duplicates (not /duplicates)", async () => {
    const { repo, calls } = spyClient();
    await repo.checkDuplicates(record);
    expect(calls[0]?.init.method).toBe("POST");
    expect(calls[0]?.url).toBe("http://svc.test/api/plans/check-duplicates");
  });

  it("merge() POSTs the merge body", async () => {
    const { repo, calls } = spyClient();
    await repo.merge({
      main_pid: "main-1",
      duplicate_pid: "dup-2",
      reason: "confirmed",
    });
    expect(calls[0]?.init.method).toBe("POST");
    expect(calls[0]?.url).toContain("/api/plans/merge");
    expect(calls[0]?.url).toBe("http://svc.test/api/plans/merge");
    expect(calls[0]?.init.body).toBe(
      JSON.stringify({
        main_pid: "main-1",
        duplicate_pid: "dup-2",
        reason: "confirmed",
      }),
    );
  });

  it("merge() omits an absent reason", async () => {
    const { repo, calls } = spyClient();
    await repo.merge({ main_pid: "main-1", duplicate_pid: "dup-2" });
    expect(calls[0]?.init.body).toBe(
      JSON.stringify({ main_pid: "main-1", duplicate_pid: "dup-2" }),
    );
  });

  it("recentMerges() GETs the merge history", async () => {
    const { repo, calls } = spyClient();
    await repo.recentMerges();
    expect(calls[0]?.init.method).toBe("GET");
    expect(calls[0]?.url).toBe("http://svc.test/api/plans/merges/recent");
  });
});

// Pins the paging contract (agents/restful.md) the `/plans` list route
// relies on: `listPage()` sends `limit` and reads the next page from
// `Link: rel="next"`; no link means the last page.
describe("PlanRepository.listPage", () => {
  /** A PlanRepository whose fetch answers with `body` and `headers`. */
  function pagedRepo(body: unknown, headers: Record<string, string>) {
    const calls: string[] = [];
    const fetchFn = (async (input: RequestInfo | URL) => {
      calls.push(String(input));
      return new Response(JSON.stringify(body), { status: 200, headers });
    }) as unknown as typeof fetch;
    const repo = new PlanRepository(
      new ApiClient({ baseUrl: "http://svc.test", fetch: fetchFn }),
    );
    return { repo, calls };
  }

  it("GETs the collection and reads the next page link", async () => {
    const { repo, calls } = pagedRepo([{ pid: "p1", name: "Apollo" }], {
      link: '</api/plans?cursor=c1>; rel="next"',
    });

    const page = await repo.listPage();

    expect(calls).toEqual(["http://svc.test/api/plans"]);
    expect(page.items).toEqual([{ pid: "p1", name: "Apollo" }]);
    expect(page.more).toBe(true);
    expect(page.next).toBe("/api/plans?cursor=c1");
  });

  it("sends limit and carries the parent roll-up query through", async () => {
    const { repo, calls } = pagedRepo([], {});

    await repo.listPage({ limit: 5 }, "port-1");

    expect(calls).toEqual(["http://svc.test/api/plans?parent=port-1&limit=5"]);
  });

  it("is the last page when there is no link", async () => {
    const { repo } = pagedRepo([{ pid: "p1", name: "Apollo" }], {});

    const page = await repo.listPage();

    expect(page.more).toBe(false);
    expect(page.next).toBeNull();
  });
});
