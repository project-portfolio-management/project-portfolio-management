// RE-1 and RE-3 (NC-1 slice 12 part l) in a real browser: `/plans/[pid]/roadmap` makes a Product plan's roadmap,
// changes its own fields with only what changed sent, marks it reviewed, and adds, changes, moves and removes items;
// translates the roadmap and its items field by field (RE-6); sets an item's details and organizations; gathers edits into one pending change set, kept through an ended session; a plan of another kind is told it has none; a slug another roadmap holds is said in the page's words. Welsh; axe.

import { test, expect, type Page } from "./test";
import AxeBuilder from "@axe-core/playwright";
import { PID, settle, stubPlansApi, whileSaving } from "./fixtures";

const item = (
  pid: string,
  title: string,
  placement: string | null,
  position: number,
  over: Record<string, unknown> = {},
) => ({
  pid,
  public_id: `R${pid.toUpperCase()}`,
  title,
  description: null,
  expected_outcome: null,
  phase: null,
  tags: [],
  organization_pids: [],
  details: [],
  placement,
  position,
  translations: {},
  ...over,
});

async function stub(
  page: Page,
  opts: {
    kind?: string;
    made?: boolean;
    putStatus?: number;
    publishConflict?: boolean;
    /** What a colleague saves, and the conflicts that makes, answered to the first preview only. */
    meanwhile?: {
      items?: Record<string, unknown>[];
      published?: boolean;
      conflicts: unknown[];
    };
    publish401?: number;
    published?: boolean;
    /** A colleague publishes after the page has read it: direct writes are refused (RE-36). */
    publishedMeanwhile?: boolean;
    /** A colleague takes it off the reader, which the page reads after a review. */
    withdrawnMeanwhile?: boolean;
    /** A colleague saves another vision, which the page reads after a review. */
    visionMeanwhile?: string;
    /** Marking it reviewed fails. */
    reviewFails?: boolean;
    /** Once something has been written, the roadmap cannot be read. */
    rereadFails?: boolean;
    /** A colleague saves this Welsh title for "Wallets", which the page reads after a review. */
    translatedMeanwhile?: string;
    /** A colleague removes an item, which the page reads after a review. */
    removedMeanwhile?: string;
  } = {},
) {
  const sent: Array<{ method: string; path: string; body: unknown }> = [];
  const made = {
    pid: "rm1",
    plan_pid: PID,
    slug: "payments",
    title: "Payments",
    vision: "Pay in a tap",
    service_description: null,
    category_pid: null,
    published: opts.published ?? false,
    reviewed_on: "2026-09-01",
    freshness: {
      state: "stale",
      stale_after_days: 42,
      stale_from: "2026-10-14",
      today: "2026-11-27",
    },
    translations: {
      cy: { title: { value: "Taliadau", needs_review: true } },
    },
    items: [
      item("a", "Tap to pay", "now", 0, { tags: ["cards"] }),
      item("b", "Wallets", "now", 1),
      item("c", "Refunds", null, 0),
    ],
  };
  let roadmap: Record<string, unknown> | null =
    opts.made === false ? null : made;
  await stubPlansApi(page);
  await page.route(`**/api/plans/${PID}`, (r) =>
    r.fulfill({
      json: {
        kind: opts.kind ?? "Product",
        name: "Payments",
        goals: [],
        keywords: [],
        tags: [],
        identifiers: [],
        relationships: [],
        same_as: [],
        alternate_names: [],
        in_language: "en",
      },
    }),
  );
  await page.route(/\/api\/plans\/[^/]+\/roadmap(\/.*)?$/, async (route) => {
    const r = route.request();
    const path = new URL(r.url()).pathname.replace(/^\/api\/proxy/, "");
    const method = r.method();
    const wrote = sent.some((s) => !s.path.endsWith("/preview"));
    if (method === "GET" && opts.rereadFails && wrote)
      return route.fulfill({ status: 503, json: { code: "unavailable" } });
    if (method === "GET")
      return roadmap
        ? route.fulfill({ json: roadmap })
        : route.fulfill({ status: 404, json: { code: "not_found" } });
    const body = r.postDataJSON() ?? null;
    sent.push({ method, path, body });
    if (opts.reviewFails && path.endsWith("/reviewed"))
      return route.fulfill({ status: 503, json: { code: "unavailable" } });
    if (opts.publishedMeanwhile && !path.includes("/publish")) {
      roadmap = { ...(roadmap ?? made), published: true };
      return route.fulfill({
        status: 409,
        json: { code: "roadmap_published", detail: "service text" },
      });
    }
    if (opts.putStatus && method === "PUT" && path.endsWith("/roadmap"))
      return route.fulfill({
        status: opts.putStatus,
        json: { code: "conflict", detail: "service text" },
      });
    const items = (roadmap?.items ?? []) as ReturnType<typeof item>[];
    // A change set's lines, as the service gives them: the roadmap's fields, items' fields, then new items.
    type Set = {
      roadmap?: Record<string, { base: unknown; value: unknown }>;
      items?: {
        pid: string;
        fields?: Record<string, { base: unknown; value: unknown }>;
        translations?: Record<
          string,
          Record<string, { base: unknown; value: unknown }>
        >;
      }[];
      new?: { title: string; placement?: string }[];
      removed?: { pid: string; base: { title: string } }[];
      order?: { placement: string | null; base: string[]; value: string[] }[];
    };
    const linesOf = (b: Set) => [
      // As the service does, a field already at its value is no change.
      ...Object.entries(b.roadmap ?? {})
        .filter(([, c]) => c.base !== c.value)
        .map(([field, c]) => ({
          subject: "roadmap",
          field,
          from: c.base,
          to: c.value,
        })),
      ...(b.items ?? []).flatMap((i) =>
        [
          ...Object.entries(i.fields ?? {}).map(([field, c]) => ({ field, c })),
          ...Object.entries(i.translations ?? {}).flatMap(([language, t]) =>
            Object.entries(t).map(([field, c]) => ({ language, field, c })),
          ),
        ].map(({ c, ...at }) => ({
          subject: "item",
          item: i.pid,
          ...at,
          from: c.base,
          to: c.value,
        })),
      ),
      ...(b.removed ?? []).map((r) => ({
        subject: "removed_item",
        item: r.pid,
        title: r.base.title,
      })),
      ...(b.order ?? []).map((o) => ({
        subject: "order",
        placement: o.placement,
        from: o.base,
        to: o.value,
      })),
      ...(b.new ?? []).map((n) => ({ subject: "new_item", title: n.title })),
    ];
    if (path.endsWith("/publish/preview")) {
      if (opts.meanwhile) {
        const { conflicts, ...saved } = opts.meanwhile;
        delete opts.meanwhile;
        roadmap = { ...roadmap, ...saved };
        return route.fulfill({
          json: { changes: [], conflicts, problems: [], would_publish: false },
        });
      }
      return route.fulfill({
        json: {
          changes: linesOf(body as Set),
          conflicts: [],
          problems: [],
          would_publish: true,
        },
      });
    }
    if (path.endsWith("/publish")) {
      if (opts.publish401 && opts.publish401-- > 0)
        return route.fulfill({
          status: 401,
          json: { error: "unauthorized", description: "service text" },
        });
      if (opts.publishConflict)
        return route.fulfill({
          status: 409,
          json: {
            error: "conflict",
            description: "service text",
            conflicts: [
              {
                subject: "roadmap",
                field: "title",
                base: "Payments",
                value: "Payments",
                current: "Pay",
              },
            ],
          },
        });
      const b = body as Set;
      const value = (f: Record<string, { value: unknown }>) =>
        Object.fromEntries(Object.entries(f).map(([k, c]) => [k, c.value]));
      roadmap = {
        ...roadmap,
        ...value(b.roadmap ?? {}),
        items: [
          ...items
            .filter((i) => !(b.removed ?? []).some((x) => x.pid === i.pid))
            .map((i) => {
              const c = (b.items ?? []).find((x) => x.pid === i.pid);
              const o = (b.order ?? []).find((x) => x.value.includes(i.pid));
              return {
                ...i,
                ...value(c?.fields ?? {}),
                ...(o && {
                  placement: o.placement,
                  position: o.value.indexOf(i.pid),
                }),
              };
            }),
          ...(b.new ?? []).map((n, k) =>
            item(`n${k}`, n.title, n.placement ?? null, 9),
          ),
        ],
      };
      return route.fulfill({ json: { applied: linesOf(b), roadmap } });
    }
    if (path.endsWith("/roadmap") && method === "PUT") {
      roadmap = {
        ...(roadmap ?? {
          pid: "rm1",
          plan_pid: PID,
          slug: "payments",
          published: false,
          reviewed_on: null,
          freshness: {
            state: "unknown",
            stale_after_days: 42,
            stale_from: null,
            today: "2026-11-27",
          },
          items: [],
          vision: null,
          service_description: null,
        }),
        ...(body as object),
      };
    } else if (path.endsWith("/reviewed")) {
      roadmap = {
        ...roadmap,
        ...(opts.withdrawnMeanwhile && { published: false }),
        ...(opts.visionMeanwhile && { vision: opts.visionMeanwhile }),
        ...(opts.translatedMeanwhile && {
          items: items.map((i) =>
            i.pid === "b"
              ? {
                  ...i,
                  translations: {
                    cy: {
                      title: {
                        value: opts.translatedMeanwhile,
                        needs_review: false,
                      },
                    },
                  },
                }
              : i,
          ),
        }),
        ...(opts.removedMeanwhile && {
          items: items.filter((i) => i.pid !== opts.removedMeanwhile),
        }),
        reviewed_on: "2026-11-27",
        freshness: {
          state: "fresh",
          stale_after_days: 42,
          stale_from: "2027-01-09",
          today: "2026-11-27",
        },
      };
    } else if (path.endsWith("/roadmap/items")) {
      const b = body as { title: string; placement?: string };
      roadmap = {
        ...roadmap,
        items: [
          ...items,
          item(
            items.length > 3 ? `d${items.length}` : "d",
            b.title,
            b.placement ?? null,
            items.filter((i) => i.placement === (b.placement ?? null)).length,
          ),
        ],
      };
    } else if (path.endsWith("/move")) {
      const b = body as { placement: string | null; index?: number };
      const id = path.split("/").at(-2)!;
      roadmap = {
        ...roadmap,
        items: items.map((i) =>
          i.pid === id
            ? { ...i, placement: b.placement, position: b.index ?? 99 }
            : i.placement === b.placement &&
                b.index !== undefined &&
                i.position >= b.index
              ? { ...i, position: i.position - 1 }
              : i,
        ),
      };
    } else if (path.endsWith("/delete")) {
      const id = path.split("/").at(-2)!;
      roadmap = { ...roadmap, items: items.filter((i) => i.pid !== id) };
    } else if (path.includes("/translations/")) {
      // A translation is stored as given, needing no review.
      const lang = path.split("/").at(-1)!;
      const id = path.split("/").at(-3)!;
      const put = (t: unknown) => {
        const all = (t ?? {}) as Record<string, Record<string, unknown>>;
        const now = { ...(all[lang] ?? {}) };
        for (const [f, v] of Object.entries(body as object))
          now[f] = { value: v, needs_review: false };
        return { ...all, [lang]: now };
      };
      roadmap =
        id === "roadmap"
          ? { ...roadmap, translations: put(roadmap?.translations) }
          : {
              ...roadmap,
              items: items.map((i) =>
                i.pid === id ? { ...i, translations: put(i.translations) } : i,
              ),
            };
    } else if (method === "PUT") {
      const id = path.split("/").at(-1)!;
      roadmap = {
        ...roadmap,
        items: items.map((i) =>
          i.pid === id ? { ...i, ...(body as object) } : i,
        ),
      };
    }
    return route.fulfill({ json: {} });
  });
  return sent;
}

test("a roadmap's state and items by placement; marked reviewed; its own fields saved with only what changed", async ({
  page,
}) => {
  const sent = await stub(page);
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  await expect(page.getByTestId("roadmap-state")).toContainText(
    "Not published",
  );
  await expect(page.getByTestId("roadmap-state")).toContainText(
    "Stale: due a review",
  );
  const now = page.getByTestId("placement-now").getByRole("listitem");
  await expect(now).toHaveCount(2);
  await expect(now.nth(0)).toContainText("Tap to pay");
  await expect(now.nth(0)).toContainText("Tags: cards");
  await expect(page.getByTestId("placement-none")).toContainText("Refunds");
  const a = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
    .analyze();
  expect(
    a.violations
      .filter((v) => v.impact === "serious" || v.impact === "critical")
      .map((v) => v.id),
  ).toEqual([]);

  await page.getByRole("button", { name: "Mark it reviewed today" }).click();
  await expect(page.getByTestId("roadmap-state")).toContainText("Fresh");
  expect(sent.at(-1)).toEqual({
    method: "PUT",
    path: `/api/plans/${PID}/roadmap/reviewed`,
    body: { today: true },
  });

  const own = page.getByRole("form", { name: "The roadmap", exact: true });
  await own.getByRole("button", { name: "Save the roadmap" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Nothing changed, so nothing was sent.",
  );
  await own.getByLabel(/^Address/).fill("Pay Now");
  await own.getByRole("button", { name: "Save the roadmap" }).click();
  await expect(page.getByTestId("roadmap-problems")).toContainText(
    "The address must be lower-case letters",
  );
  await own.getByLabel(/^Address/).fill("pay-now");
  await own.getByLabel(/^Vision/).fill("");
  await own.getByRole("button", { name: "Save the roadmap" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Saved the roadmap.",
  );
  expect(sent.at(-1)).toEqual({
    method: "PUT",
    path: `/api/plans/${PID}/roadmap`,
    body: { slug: "pay-now", vision: "" },
  });
});

test("items are added, changed, moved up, moved to another placement, and removed after a question", async ({
  page,
}) => {
  const sent = await stub(page);
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const add = page.getByRole("form", { name: "Add an item" });
  await add
    .getByRole("combobox", { name: "Where it goes" })
    .selectOption("later");
  await add.getByLabel(/^Title/).fill(" Instalments ");
  await add.getByLabel(/^Tags/).fill("credit, Credit");
  await add.getByRole("button", { name: "Add the item" }).click();
  await expect(page.getByTestId("roadmap-problems")).toHaveText(
    "Each tag may appear only once.",
  );
  await add.getByLabel(/^Tags/).fill("credit");
  await add.getByRole("button", { name: "Add the item" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Added “Instalments”.",
  );
  expect(sent.at(-1)).toEqual({
    method: "POST",
    path: `/api/plans/${PID}/roadmap/items`,
    body: { title: "Instalments", tags: ["credit"], placement: "later" },
  });
  await expect(page.getByTestId("placement-later")).toContainText(
    "Instalments",
  );

  const now = page.getByTestId("placement-now").getByRole("listitem");
  await now.nth(1).getByRole("button", { name: "Up" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Moved “Wallets” to Now.",
  );
  expect(sent.at(-1)).toEqual({
    method: "POST",
    path: `/api/plans/${PID}/roadmap/items/b/move`,
    body: { placement: "now", index: 0 },
  });

  const refunds = page
    .getByTestId("placement-none")
    .getByRole("listitem")
    .nth(0);
  await refunds.getByRole("combobox", { name: "Move to" }).selectOption("next");
  await refunds.getByRole("button", { name: "Move", exact: true }).click();
  await expect(page.getByTestId("placement-next")).toContainText("Refunds");
  expect(sent.at(-1)).toEqual({
    method: "POST",
    path: `/api/plans/${PID}/roadmap/items/c/move`,
    body: { placement: "next" },
  });

  const tap = page
    .getByTestId("placement-now")
    .getByRole("listitem")
    .filter({ hasText: "Tap to pay" });
  await tap.getByRole("button", { name: "Change" }).click();
  const form = page.getByRole("form", { name: "Change “Tap to pay”" });
  await form.getByRole("button", { name: "Save the item" }).click();
  await expect(form).toHaveCount(0);
  // Cancel leaves the item as it was, and opening again starts from it.
  await tap.getByRole("button", { name: "Change" }).click();
  await form.getByLabel(/^Phase/).fill("Alpha");
  await form.getByRole("button", { name: "Cancel" }).click();
  await expect(form).toHaveCount(0);
  await tap.getByRole("button", { name: "Change" }).click();
  await expect(form.getByLabel(/^Phase/)).toHaveValue("");
  await form.getByLabel(/^Phase/).fill("Beta");
  await form.getByRole("button", { name: "Save the item" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Saved “Tap to pay”.",
  );
  expect(sent.at(-1)).toEqual({
    method: "PUT",
    path: `/api/plans/${PID}/roadmap/items/a`,
    body: { phase: "Beta" },
  });

  const ask = page.getByRole("alertdialog");
  await tap.getByRole("button", { name: "Remove" }).click();
  await expect(ask).toContainText(
    "Its public id is never given to another item.",
  );
  await ask.getByRole("button", { name: "OK" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Removed “Tap to pay”.",
  );
  expect(sent.at(-1)).toEqual({
    method: "POST",
    path: `/api/plans/${PID}/roadmap/items/a/delete`,
    body: null,
  });
});

test("a Product plan makes its roadmap from a title; a slug taken is said in the page's words", async ({
  page,
}) => {
  const sent = await stub(page, { made: false, putStatus: 409 });
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const make = page.getByRole("form", { name: "Make the roadmap" });
  await make.getByLabel(/^Title/).fill(" Payments ");
  await make.getByRole("button", { name: "Make the roadmap now" }).click();
  await expect(page.getByTestId("roadmap-error")).toHaveText(
    "Another roadmap has or had that address; choose another.",
  );
  await expect(page.getByText("service text")).toHaveCount(0);
  expect(sent).toEqual([
    {
      method: "PUT",
      path: `/api/plans/${PID}/roadmap`,
      body: { title: "Payments" },
    },
  ]);
});

test("a plan of another kind is told it has no roadmap; the page reads in Welsh", async ({
  page,
}) => {
  await stub(page, { kind: "Project", made: false });
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await expect(page.getByTestId("roadmap-not-product")).toBeVisible();
  await expect(page.getByRole("form")).toHaveCount(0);
  await page.goto(`/cy-001/plans/${PID}/roadmap`);
  await expect(
    page.getByRole("heading", { level: 1, name: "Map ffordd y cynnyrch" }),
  ).toBeVisible();
});

test("publishing goes as one change set: previewed, then published; a conflict meanwhile is said and nothing published (RE-2)", async ({
  page,
}) => {
  const sent = await stub(page);
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  await page.getByRole("button", { name: "Publish it…" }).click();
  const preview = page.getByTestId("publish-preview");
  await expect(preview.getByTestId("preview-changes")).toHaveText(
    "Published on the public reader: from no to yes",
  );
  expect(sent.at(-1)).toEqual({
    method: "POST",
    path: `/api/plans/${PID}/roadmap/publish/preview`,
    body: { roadmap: { published: { base: false, value: true } } },
  });
  // The question names the product and says what becomes public; Cancel publishes nothing.
  const ask = page.getByRole("alertdialog");
  await preview.getByRole("button", { name: "Publish the change set" }).click();
  await expect(ask).toContainText(
    "Publish these changes to “Payments”? Anyone can read them",
  );
  await ask.getByRole("button", { name: "Cancel" }).click();
  expect(sent).toHaveLength(1);
  await preview.getByRole("button", { name: "Publish the change set" }).click();
  await ask.getByRole("button", { name: "OK" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Published the change set.",
  );
  await expect(page.getByTestId("roadmap-state")).toContainText("Published");
  expect(sent.at(-1)).toEqual({
    method: "POST",
    path: `/api/plans/${PID}/roadmap/publish`,
    body: { roadmap: { published: { base: false, value: true } } },
  });
  await expect(
    page.getByRole("button", { name: "Take it off the public reader…" }),
  ).toBeVisible();
});

test("a change set refused for a conflict names it in the page's words", async ({
  page,
}) => {
  await stub(page, { publishConflict: true });
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  await page.getByRole("button", { name: "Publish it…" }).click();
  await page
    .getByTestId("publish-preview")
    .getByRole("button", { name: "Publish the change set" })
    .click();
  await page
    .getByRole("alertdialog")
    .getByRole("button", { name: "OK" })
    .click();
  await expect(page.getByTestId("roadmap-error")).toHaveText(
    /^Someone else changed the roadmap meanwhile/,
  );
  await expect(page.getByTestId("preview-conflicts")).toHaveText(
    /^Title\s+Saved now: Pay\s+Yours: Payments$/,
  );
  await expect(page.getByText("service text")).toHaveCount(0);
  await expect(
    page
      .getByTestId("publish-preview")
      .getByRole("button", { name: "Publish the change set" }),
  ).toHaveCount(0);
});

test("a roadmap is filed under a category, a retired one shown only while it is the roadmap's (RE-7)", async ({
  page,
}) => {
  const sent = await stub(page);
  await page.route("**/api/roadmap-categories", (r) =>
    r.fulfill({
      json: {
        categories: [
          { pid: "c1", name: "Patients", translations: {}, active: true },
          { pid: "c2", name: "Staff", translations: {}, active: false },
        ],
      },
    }),
  );
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const own = page.getByRole("form", { name: "The roadmap", exact: true });
  const picker = own.getByRole("combobox", { name: "Category (optional)" });
  await expect(picker.getByRole("option")).toHaveText([
    "No category",
    "Patients",
  ]);
  await picker.selectOption("c1");
  await own.getByRole("button", { name: "Save the roadmap" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Saved the roadmap.",
  );
  expect(sent.at(-1)).toEqual({
    method: "PUT",
    path: `/api/plans/${PID}/roadmap`,
    body: { category_pid: "c1" },
  });
});

test("the roadmap and an item are translated field by field; a moved source is marked; tags keep their count (RE-6)", async ({
  page,
}) => {
  const sent = await stub(page);
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const tr = page.getByTestId("translations");
  await expect(tr.getByTestId("tr-summary")).toHaveText(
    "cy (needing review: 1)",
  );
  const own = tr.getByRole("form", { name: "The roadmap's own fields" });
  await expect(own.getByLabel(/^Title/)).toHaveValue("Taliadau");
  await expect(own).toContainText("its source changed since: check it");
  await own.getByRole("button", { name: "Save the translation" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Nothing changed, so nothing was sent.",
  );
  await own.getByLabel(/^Vision/).fill(" Talu mewn tap ");
  await own.getByRole("button", { name: "Save the translation" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Saved the translation into cy.",
  );
  expect(sent.at(-1)).toEqual({
    method: "PUT",
    path: `/api/plans/${PID}/roadmap/translations/cy`,
    body: { vision: "Talu mewn tap" },
  });

  await tr.getByText("Item: Tap to pay").click();
  const it = tr.getByRole("form", { name: "Item: Tap to pay" });
  await it.getByLabel(/^Tags/).fill("cardiau, arian");
  await it.getByRole("button", { name: "Save the translation" }).click();
  await expect(tr.getByTestId("tr-problems")).toHaveText(
    /give as many tags as the source has/,
  );
  await it.getByLabel(/^Tags/).fill("cardiau");
  await it.getByRole("button", { name: "Save the translation" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Saved the translation into cy.",
  );
  expect(sent.at(-1)).toEqual({
    method: "PUT",
    path: `/api/plans/${PID}/roadmap/items/a/translations/cy`,
    body: { tags: ["cardiau"] },
  });

  await tr.getByLabel(/^Language code/).fill("not a code");
  await own.getByRole("button", { name: "Save the translation" }).click();
  await expect(page.getByTestId("roadmap-error")).toHaveText(
    "Give a language code such as cy or zh-cn.",
  );
});

test("an item's details are indented lines and its organizations are picked from the active ones; only what changed is sent", async ({
  page,
}) => {
  const sent = await stub(page);
  await page.route("**/api/organizations", (r) =>
    r.fulfill({
      json: {
        organizations: [
          {
            pid: "o1",
            name: "Swansea Bay University Health Board",
            kind: "delivery",
            active: true,
            audience: "org:o1",
            short_name: "Swansea Bay",
            translations: {},
          },
          {
            pid: "o2",
            name: "Old Partner",
            kind: "partner",
            active: false,
            audience: "org:o2",
            translations: {},
          },
          {
            pid: "o3",
            name: "Digital Health and Care Wales",
            kind: "delivery",
            active: true,
            audience: "org:o3",
            national: true,
            translations: {},
          },
        ],
      },
    }),
  );
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const tap = page
    .getByTestId("placement-now")
    .getByRole("listitem")
    .filter({ hasText: "Tap to pay" })
    .first();
  await tap.getByRole("button", { name: "Change" }).click();
  const form = page.getByRole("form", { name: "Change “Tap to pay”" });
  const who = form.getByRole("group", { name: "Who it is for (optional)" });
  await expect(who.getByRole("checkbox")).toHaveCount(2);
  await expect(who.getByText("Old Partner")).toHaveCount(0);
  await form.getByLabel(/^Details/).fill("  Cards");
  await form.getByRole("button", { name: "Save the item" }).click();
  // The problem is said beside its own field, which takes the focus.
  await expect(form.getByLabel(/^Details/)).toBeFocused();
  await expect(form.getByLabel(/^Details/)).toHaveAccessibleDescription(
    /^The first detail line is at the top/,
  );
  await form.getByLabel(/^Details/).fill("Cards\n  Debit\n  Credit");
  await who
    .getByRole("checkbox", { name: "Swansea Bay University Health Board" })
    .check();
  await form.getByRole("button", { name: "Save the item" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Saved “Tap to pay”.",
  );
  expect(sent.at(-1)).toEqual({
    method: "PUT",
    path: `/api/plans/${PID}/roadmap/items/a`,
    body: {
      details: [
        { text: "Cards", level: 0 },
        { text: "Debit", level: 1 },
        { text: "Credit", level: 1 },
      ],
      organization_pids: ["o1"],
    },
  });
  await expect(tap.getByTestId("details-a").getByRole("listitem")).toHaveText([
    "Cards",
    "Debit",
    "Credit",
  ]);
  await expect(tap).toContainText("For: Swansea Bay University Health Board");
  const a = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
    .analyze();
  expect(
    a.violations
      .filter((v) => v.impact === "serious" || v.impact === "critical")
      .map((v) => v.id),
  ).toEqual([]);
});

test("edits gathered into one pending change set are shown, kept through an ended session, and published together (RE-2, RE-13)", async ({
  page,
}) => {
  const sent = await stub(page, { publish401: 1 });
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const pending = page.getByTestId("pending");
  await pending
    .getByRole("checkbox", { name: "Gather my edits into one change set" })
    .check();

  const own = page.getByRole("form", { name: "The roadmap", exact: true });
  await own.getByLabel(/^Address/).fill("pay-now");
  await own.getByRole("button", { name: "Save the roadmap" }).click();
  await expect(pending.getByTestId("pending-lines")).toHaveText(
    "Address: from payments to pay-now",
  );
  // Back at what was read, it drops out.
  await own.getByLabel(/^Address/).fill("payments");
  await own.getByRole("button", { name: "Save the roadmap" }).click();
  await expect(pending.getByTestId("pending-count")).toHaveCount(0);
  await own.getByLabel(/^Title/).fill("Payments now");
  await own.getByRole("button", { name: "Save the roadmap" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Gathered; 1 pending.",
  );
  await expect(own.getByLabel(/^Title/)).toHaveValue("Payments now");

  const tap = page
    .getByTestId("placement-now")
    .getByRole("listitem")
    .filter({ hasText: "Tap to pay" })
    .first();
  await tap.getByRole("button", { name: "Change" }).click();
  const form = page.getByRole("form", { name: "Change “Tap to pay”" });
  await form.getByLabel(/^Phase/).fill("Beta");
  await form.getByRole("button", { name: "Save the item" }).click();
  await expect(tap).toContainText("Phase: Beta");

  const add = page.getByRole("form", { name: "Add an item" });
  await add.getByLabel(/^Title/).fill("Instalments");
  await add.getByRole("button", { name: "Add the item" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Gathered; 3 pending.",
  );
  await expect(
    pending.getByTestId("pending-lines").getByRole("listitem"),
  ).toHaveText([
    "Title: from Payments to Payments now",
    "“Tap to pay”, Phase: from none to Beta",
    /^A new item: “Instalments”/,
  ]);
  await expect(pending.getByRole("checkbox")).toBeDisabled();
  expect(sent.filter((s) => s.method !== "GET")).toEqual([]);

  // Leaving by a link asks first; staying keeps everything.
  page.once("dialog", (d) => void d.dismiss());
  await page.getByRole("link", { name: /back/i }).first().click();
  await expect(pending.getByTestId("pending-count")).toHaveText("Pending: 3");

  await pending
    .getByRole("button", { name: "Preview the pending changes" })
    .click();
  const preview = page.getByTestId("publish-preview");
  await expect(
    preview.getByTestId("preview-changes").getByRole("listitem"),
  ).toHaveCount(3);
  await preview.getByRole("button", { name: "Publish the change set" }).click();
  await expect(
    page.getByTestId("roadmap-error").getByRole("link", { name: /sign in/i }),
  ).toBeVisible();
  await expect(pending.getByTestId("pending-count")).toHaveText("Pending: 3");
  await expect(page.getByText("service text")).toHaveCount(0);

  await preview.getByRole("button", { name: "Publish the change set" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Published the change set.",
  );
  expect(sent.at(-1)).toEqual({
    method: "POST",
    path: `/api/plans/${PID}/roadmap/publish`,
    body: {
      roadmap: {
        title: { base: "Payments", value: "Payments now" },
        // What the lead saw: a roadmap published meanwhile is a conflict (RE-36).
        published: { base: false, value: false },
      },
      items: [{ pid: "a", fields: { phase: { base: null, value: "Beta" } } }],
      new: [{ title: "Instalments", placement: "now" }],
    },
  });
  await expect(pending.getByTestId("pending-count")).toHaveCount(0);
  await expect(page.getByTestId("placement-now")).toContainText("Instalments");
  await expect(pending.getByRole("checkbox")).toBeEnabled();
});

test("gathered edits are discarded only after a question", async ({ page }) => {
  await stub(page);
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const pending = page.getByTestId("pending");
  await pending
    .getByRole("checkbox", { name: "Gather my edits into one change set" })
    .check();
  const own = page.getByRole("form", { name: "The roadmap", exact: true });
  await own.getByLabel(/^Vision/).fill("Pay by phone");
  await own.getByRole("button", { name: "Save the roadmap" }).click();
  await expect(pending.getByTestId("pending-count")).toHaveText("Pending: 1");
  // Typed and not gathered, which the question does not name, so it stays (RE-40).
  const tr = page.getByRole("form", { name: "The roadmap's own fields" });
  await own.getByLabel(/^Title/).fill("Pay");
  await tr.getByLabel(/^Vision/).fill("Talu â ffôn");
  const ask = page.getByRole("alertdialog");
  await pending
    .getByRole("button", { name: "Discard the pending changes" })
    .click();
  await expect(ask).toContainText("Discard all 1 pending changes?");
  await ask.getByRole("button", { name: "Cancel" }).click();
  await expect(pending.getByTestId("pending-count")).toHaveText("Pending: 1");
  await pending
    .getByRole("button", { name: "Discard the pending changes" })
    .click();
  await ask.getByRole("button", { name: "OK" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Discarded the pending changes.",
  );
  await expect(own.getByLabel(/^Vision/)).toHaveValue("Pay in a tap");
  await expect(own.getByLabel(/^Title/)).toHaveValue("Pay");
  await expect(tr.getByLabel(/^Vision/)).toHaveValue("Talu â ffôn");
});

/** The page with gathering on, and its parts. */
async function gatheringOn(page: Page) {
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const pending = page.getByTestId("pending");
  await pending
    .getByRole("checkbox", { name: "Gather my edits into one change set" })
    .check();
  const itemIn = (placement: string, title: string) =>
    page
      .getByTestId(`placement-${placement}`)
      .getByRole("listitem")
      .filter({ hasText: title })
      .first();
  return {
    pending,
    lines: pending.getByTestId("pending-lines").getByRole("listitem"),
    itemIn,
    preview: page.getByTestId("publish-preview"),
  };
}

test("an edited item removed, put back and moved twice keeps its wording, as one order change (RE-37, DHCW journey 4)", async ({
  page,
}) => {
  const sent = await stub(page);
  const { pending, lines, itemIn, preview } = await gatheringOn(page);
  const tap = itemIn("now", "Tap to pay");
  await tap.getByRole("button", { name: "Change" }).click();
  const form = page.getByRole("form", { name: "Change “Tap to pay”" });
  await form.getByLabel(/^Phase/).fill("Beta");
  await form.getByRole("button", { name: "Save the item" }).click();

  // Removing asks nothing, as nothing is sent: the item leaves the page, and its edits wait with it.
  await tap.getByRole("button", { name: "Remove" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Removed: “Tap to pay” Gathered; 1 pending.",
  );
  await expect(tap).toHaveCount(0);
  await expect(lines).toHaveText([/^Removed: “Tap to pay”/]);
  await pending.getByRole("button", { name: "Put it back" }).click();
  await expect(tap).toContainText("Phase: Beta");

  // To Next, then back to Now, last: two moves, one changed order.
  await tap.getByRole("combobox", { name: "Move to" }).selectOption("next");
  await tap.getByRole("button", { name: "Move", exact: true }).click();
  await expect(lines).toHaveText([
    "“Tap to pay”, Phase: from none to Beta",
    "Order of Now: from Tap to pay, Wallets to Wallets",
    "Order of Next: from none to Tap to pay",
  ]);
  const inNext = itemIn("next", "Tap to pay");
  await inNext.getByRole("combobox", { name: "Move to" }).selectOption("now");
  await inNext.getByRole("button", { name: "Move", exact: true }).click();
  await expect(lines).toHaveText([
    "“Tap to pay”, Phase: from none to Beta",
    "Order of Now: from Tap to pay, Wallets to Wallets, Tap to pay",
  ]);

  // A gathered new item is dropped, not removed.
  const add = page.getByRole("form", { name: "Add an item" });
  await add.getByLabel(/^Title/).fill("Instalments");
  await add.getByRole("button", { name: "Add the item" }).click();
  await expect(lines).toHaveCount(3);
  await pending.getByRole("button", { name: "Drop it" }).click();
  await expect(lines).toHaveCount(2);
  expect(sent).toEqual([]);

  await pending
    .getByRole("button", { name: "Preview the pending changes" })
    .click();
  await expect(
    preview.getByTestId("preview-changes").getByRole("listitem"),
  ).toHaveCount(2);
  await preview.getByRole("button", { name: "Publish the change set" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Published the change set.",
  );
  expect(sent.at(-1)!.body).toEqual({
    roadmap: { published: { base: false, value: false } },
    items: [{ pid: "a", fields: { phase: { base: null, value: "Beta" } } }],
    order: [{ placement: "now", base: ["a", "b"], value: ["b", "a"] }],
  });
  await expect(
    page.getByTestId("placement-now").locator("ol > li strong"),
  ).toHaveText(["Wallets", "Tap to pay"]);
});

test("an edit gathered after a preview closes it, so nothing is published unseen (RE-37)", async ({
  page,
}) => {
  await stub(page);
  const { pending, itemIn, preview } = await gatheringOn(page);
  await itemIn("now", "Wallets").getByRole("button", { name: "Up" }).click();
  await pending
    .getByRole("button", { name: "Preview the pending changes" })
    .click();
  await expect(preview).toBeVisible();
  await itemIn("now", "Tap to pay")
    .getByRole("button", { name: "Remove" })
    .click();
  await expect(preview).toHaveCount(0);
});

test("typed text that is not saved is not lost to a preview (RE-37)", async ({
  page,
}) => {
  const sent = await stub(page);
  const { pending, itemIn, preview } = await gatheringOn(page);
  await itemIn("now", "Wallets").getByRole("button", { name: "Up" }).click();
  const own = page.getByRole("form", { name: "The roadmap", exact: true });
  await own.getByLabel(/^Vision/).fill("Pay by phone");
  const ask = pending.getByRole("button", {
    name: "Preview the pending changes",
  });
  await ask.click();
  await expect(page.getByTestId("roadmap-problems")).toHaveText(
    /^You have typed changes that are neither saved nor gathered/,
  );
  await expect(own.getByLabel(/^Vision/)).toHaveValue("Pay by phone");
  expect(sent).toEqual([]);
  await own.getByRole("button", { name: "Save the roadmap" }).click();
  await ask.click();
  await expect(preview).toBeVisible();
});

test("a translation is gathered with the text it was made from (RE-37)", async ({
  page,
}) => {
  const sent = await stub(page);
  const { pending, lines, preview } = await gatheringOn(page);
  const tr = page.getByRole("form", { name: "The roadmap's own fields" });
  // A code in capitals finds the Welsh that is stored, and what is gathered for it is not taken for typed text.
  const code = page.getByTestId("translations").getByLabel(/^Language/);
  await code.fill(" CY ");
  await code.blur();
  await expect(code).toHaveValue("cy");
  await expect(tr.getByLabel(/^Title/)).toHaveValue("Taliadau");
  await tr.getByLabel(/^Vision/).fill("Talu â thap");
  // Another language would replace what was typed for this one, so it waits.
  await code.fill("fr");
  await code.blur();
  const held = page.getByTestId("lang-held");
  await expect(held).toContainText("What you typed is for “cy”.");
  // Nothing is saved while it could be for either language.
  await tr.getByRole("button", { name: "Save the translation" }).click();
  await expect(lines).toHaveCount(0);
  await expect(tr.getByLabel(/^Vision/)).toHaveValue("Talu â thap");
  // Cleared, the change of language goes on; French has no title yet.
  await tr.getByLabel(/^Vision/).fill("");
  await expect(held).toHaveCount(0);
  await expect(tr.getByLabel(/^Title/)).toHaveValue("");
  await code.fill("cy");
  await code.blur();
  await tr.getByLabel(/^Vision/).fill("Talu â thap");
  await tr.getByRole("button", { name: "Save the translation" }).click();
  await expect(lines).toHaveText(["Vision in cy: from none to Talu â thap"]);
  await pending
    .getByRole("button", { name: "Preview the pending changes" })
    .click();
  await expect(preview).toBeVisible();
  expect(sent.at(-1)!.body).toEqual({
    roadmap: { published: { base: false, value: false } },
    translations: {
      cy: {
        vision: { base: null, value: "Talu â thap", source: "Pay in a tap" },
      },
    },
  });
});

test("a translation its text no longer fits is dropped, said, and gone from its box (RE-37)", async ({
  page,
}) => {
  await stub(page);
  const { pending, lines, itemIn, preview } = await gatheringOn(page);
  await page.getByTestId("translations").getByText("Item: Tap to pay").click();
  const tr = page.getByRole("form", { name: "Item: Tap to pay" });
  await tr.getByLabel(/^Tags/).fill("cardiau");
  await tr.getByRole("button", { name: "Save the translation" }).click();
  await expect(lines).toHaveCount(1);
  await itemIn("now", "Tap to pay")
    .getByRole("button", { name: "Change" })
    .click();
  const form = page.getByRole("form", { name: "Change “Tap to pay”" });
  await form.getByLabel(/^Tags/).fill("cards, phones");
  await form.getByRole("button", { name: "Save the item" }).click();
  await expect(page.getByTestId("roadmap-notice")).toContainText(
    "A gathered translation no longer fits the new text, so it was dropped.",
  );
  await expect(lines).toHaveText([
    "“Tap to pay”, Tags: from cards to cards, phones",
  ]);
  await expect(tr.getByLabel(/^Tags/)).toHaveValue("");
  await pending
    .getByRole("button", { name: "Preview the pending changes" })
    .click();
  await expect(preview).toBeVisible();
});

test("each conflict is settled between the saved value and the lead's, then reviewed again (RE-37)", async ({
  page,
}) => {
  const sent = await stub(page, {
    meanwhile: {
      items: [
        item("a", "Tap to pay", "now", 0, { tags: ["cards"], phase: "Live" }),
        item("b", "Wallets and passes", "now", 1),
        item("e", "Vouchers", "now", 2),
      ],
      conflicts: [
        {
          subject: "item",
          item: "a",
          field: "phase",
          base: null,
          value: "Beta",
          current: "Live",
        },
        {
          subject: "order",
          placement: "now",
          base: ["a", "b"],
          value: ["b", "a"],
          current: ["a", "b", "e"],
        },
        {
          subject: "item",
          item: "c",
          field: null,
          gone: true,
        },
      ],
    },
  });
  const { pending, itemIn, preview } = await gatheringOn(page);
  const tap = itemIn("now", "Tap to pay");
  await tap.getByRole("button", { name: "Change" }).click();
  const form = page.getByRole("form", { name: "Change “Tap to pay”" });
  await form.getByLabel(/^Phase/).fill("Beta");
  await form.getByRole("button", { name: "Save the item" }).click();
  await tap.getByRole("button", { name: "Down" }).click();
  await itemIn("none", "Refunds")
    .getByRole("button", { name: "Remove" })
    .click();
  await pending
    .getByRole("button", { name: "Preview the pending changes" })
    .click();

  const phase = preview.getByRole("group", { name: "In “Tap to pay”: Phase" });
  await expect(phase.getByRole("radio")).toHaveCount(2);
  await expect(phase).toContainText("Saved now: Live");
  const order = preview.getByRole("group", { name: "Order of Now" });
  await expect(order).toContainText(
    "Saved now: Tap to pay, Wallets and passes, Vouchers",
  );
  await expect(preview).toContainText(
    "“Refunds” is no longer there. Your change to it will be dropped.",
  );
  const axe = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
    .analyze();
  expect(
    axe.violations
      .filter((v) => v.impact === "serious" || v.impact === "critical")
      .map((v) => v.id),
  ).toEqual([]);

  await phase.getByRole("radio", { name: "Yours: Beta" }).check();
  await preview.getByRole("button", { name: "Review again" }).click();
  await expect(page.getByTestId("roadmap-problems")).toHaveText(
    "Choose one for every conflict first.",
  );
  await order.getByRole("radio", { name: /^Yours/ }).check();
  await preview.getByRole("button", { name: "Review again" }).click();
  await expect(preview.getByTestId("preview-changes")).toBeVisible();
  // The lead's values over what is saved now; the colleague's new item keeps its place, last.
  expect(sent.at(-1)!.body).toEqual({
    roadmap: { published: { base: false, value: false } },
    items: [{ pid: "a", fields: { phase: { base: "Live", value: "Beta" } } }],
    order: [
      { placement: "now", base: ["a", "b", "e"], value: ["b", "a", "e"] },
    ],
  });
});

test("a published roadmap's page offers no direct save: every edit waits for a publish that says it is public (RE-36)", async ({
  page,
}) => {
  const sent = await stub(page, { published: true });
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const pending = page.getByTestId("pending");
  await expect(pending.getByTestId("gather-always")).toContainText(
    "This roadmap is published",
  );
  await expect(pending.getByRole("checkbox")).toHaveCount(0);

  const own = page.getByRole("form", { name: "The roadmap", exact: true });
  await own.getByLabel(/^Vision/).fill("Pay by phone");
  await own.getByRole("button", { name: "Save the roadmap" }).click();
  const now = page.getByTestId("placement-now").getByRole("listitem");
  const tap = now.filter({ hasText: "Tap to pay" }).first();
  await tap.getByRole("button", { name: "Change" }).click();
  const form = page.getByRole("form", { name: "Change “Tap to pay”" });
  await form.getByLabel(/^Phase/).fill("Beta");
  await form.getByRole("button", { name: "Save the item" }).click();
  await tap.getByRole("button", { name: "Down" }).click();
  const add = page.getByRole("form", { name: "Add an item" });
  await add.getByLabel(/^Title/).fill("Instalments");
  await add.getByRole("button", { name: "Add the item" }).click();
  const tr = page.getByRole("form", { name: "The roadmap's own fields" });
  await tr.getByLabel(/^Vision/).fill("Talu â ffôn");
  await tr.getByRole("button", { name: "Save the translation" }).click();
  await now
    .filter({ hasText: "Wallets" })
    .first()
    .getByRole("button", { name: "Remove" })
    .click();
  await expect(pending.getByTestId("pending-count")).toHaveText("Pending: 5");
  expect(sent).toEqual([]);

  await pending
    .getByRole("button", { name: "Preview the pending changes" })
    .click();
  const preview = page.getByTestId("publish-preview");
  await preview.getByRole("button", { name: "Publish the change set" }).click();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText("Publish these changes to “Payments”?");
  await ask.getByRole("button", { name: "OK" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Published the change set.",
  );
  expect(sent.map((s) => s.path.split("/roadmap/")[1])).toEqual([
    "publish/preview",
    "publish",
  ]);
});

test("a roadmap published since the page read it saves nothing, keeps what was typed, and gathers the next try (RE-36)", async ({
  page,
}) => {
  const sent = await stub(page, { publishedMeanwhile: true });
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const own = page.getByRole("form", { name: "The roadmap", exact: true });
  await own.getByLabel(/^Vision/).fill("Pay by phone");
  const save = own.getByRole("button", { name: "Save the roadmap" });
  await save.click();
  await expect(page.getByTestId("roadmap-error")).toContainText(
    "This roadmap has been published since this page read it",
  );
  await expect(page.getByText("service text")).toHaveCount(0);
  await expect(own.getByLabel(/^Vision/)).toHaveValue("Pay by phone");
  await save.click();
  await expect(page.getByTestId("pending-count")).toHaveText("Pending: 1");
  expect(sent).toHaveLength(1);
});

for (const side of ["Saved now: yes", "Yours: no"] as const)
  test(`edits gathered over a roadmap published meanwhile are a conflict, not a silent publish: ${side} (RE-36)`, async ({
    page,
  }) => {
    const sent = await stub(page, {
      meanwhile: {
        published: true,
        conflicts: [
          {
            subject: "roadmap",
            field: "published",
            base: false,
            value: false,
            current: true,
          },
        ],
      },
    });
    const { pending, itemIn, preview } = await gatheringOn(page);
    await itemIn("now", "Wallets").getByRole("button", { name: "Up" }).click();
    await pending
      .getByRole("button", { name: "Preview the pending changes" })
      .click();
    await preview.getByRole("radio", { name: side }).check();
    await preview.getByRole("button", { name: "Review again" }).click();
    const publish = preview.getByRole("button", {
      name: "Publish the change set",
    });
    await publish.click();
    const ask = page.getByRole("alertdialog");
    const order = [{ placement: "now", base: ["a", "b"], value: ["b", "a"] }];
    if (side === "Yours: no") {
      // It comes off the reader again, so nothing becomes public and nothing is asked.
      await expect(page.getByTestId("roadmap-notice")).toBeVisible();
      expect(sent.at(-1)!.body).toEqual({
        roadmap: { published: { base: true, value: false } },
        order,
      });
      return;
    }
    await expect(ask).toContainText("Anyone can read them");
    await ask.getByRole("button", { name: "OK" }).click();
    await expect(page.getByTestId("roadmap-notice")).toBeVisible();
    expect(sent.at(-1)!.body).toEqual({ order });
  });

test("edits pending on a roadmap withdrawn since stay gathered, and so do the next ones (RE-36)", async ({
  page,
}) => {
  const sent = await stub(page, { published: true, withdrawnMeanwhile: true });
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const own = page.getByRole("form", { name: "The roadmap", exact: true });
  const save = own.getByRole("button", { name: "Save the roadmap" });
  const pending = page.getByTestId("pending");
  await own.getByLabel(/^Vision/).fill("Pay by phone");
  await save.click();
  await page.getByRole("button", { name: "Mark it reviewed today" }).click();
  await expect(pending.getByRole("checkbox")).toBeChecked();
  await expect(pending.getByRole("checkbox")).toBeDisabled();
  await own.getByLabel(/^Vision/).fill("Pay anywhere");
  await save.click();
  await expect(pending.getByTestId("pending-lines")).toHaveText(
    "Vision: from Pay in a tap to Pay anywhere",
  );
  expect(sent.map((s) => s.path.split("/roadmap")[1])).toEqual(["/reviewed"]);
});

test("a roadmap a colleague made and published first is read, with what was typed kept over it (RE-36)", async ({
  page,
}) => {
  const sent = await stub(page, { made: false, publishedMeanwhile: true });
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const make = page.getByRole("form", { name: "Make the roadmap" });
  await make.getByLabel(/^Title/).fill("Payments for all");
  await make.getByRole("button", { name: "Make the roadmap now" }).click();
  await expect(page.getByTestId("roadmap-error")).toContainText(
    "This roadmap has been published since this page read it",
  );
  const own = page.getByRole("form", { name: "The roadmap", exact: true });
  await expect(own.getByLabel(/^Title/)).toHaveValue("Payments for all");
  await expect(own.getByLabel(/^Vision/)).toHaveValue("Pay in a tap");
  await own.getByRole("button", { name: "Save the roadmap" }).click();
  await expect(page.getByTestId("pending-lines")).toHaveText(
    "Title: from Payments to Payments for all",
  );
  expect(sent).toHaveLength(1);
});

test("several titles are added in a row, each last in the chosen placement (RE-40)", async ({
  page,
}) => {
  const sent = await stub(page);
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const add = page.getByRole("form", { name: "Add an item" });
  const title = add.getByLabel(/^Title/);
  await add.getByRole("combobox").selectOption("next");
  for (const name of ["Instalments", "Receipts"]) {
    await title.fill(name);
    await add.getByRole("button", { name: "Add the item" }).click();
    await expect(page.getByTestId("placement-next")).toContainText(name);
    await expect(title).toHaveValue("");
    await expect(title).toBeFocused();
  }
  expect(sent.map((s) => s.body)).toEqual([
    { title: "Instalments", placement: "next" },
    { title: "Receipts", placement: "next" },
  ]);
  // A title typed and not added is not left behind without a question.
  await title.fill("Refund times");
  const question = page.waitForEvent("dialog");
  const leave = page.getByRole("link", { name: /back/i }).first().click();
  await (await question).dismiss();
  await leave;
  await expect(title).toHaveValue("Refund times");
});

for (const fails of [false, true])
  test(`the publish question offers a review, unticked, and says that pending changes go too${fails ? "; a review that fails leaves the publish standing" : ""} (RE-40)`, async ({
    page,
  }) => {
    const sent = await stub(page, { reviewFails: fails });
    const { itemIn, preview } = await gatheringOn(page);
    await itemIn("now", "Wallets").getByRole("button", { name: "Up" }).click();
    await page.getByRole("button", { name: "Publish it…" }).click();
    await preview
      .getByRole("button", { name: "Publish the change set" })
      .click();
    const ask = page.getByRole("alertdialog");
    await expect(ask).toContainText(
      "It is not public now, and your pending changes go with it.",
    );
    const review = ask.getByRole("checkbox", {
      name: "Mark it reviewed today",
    });
    await expect(review).not.toBeChecked();
    await review.check();
    await ask.getByRole("button", { name: "OK" }).click();
    // Said once the review is answered and the page read again.
    await expect(page.getByTestId("roadmap-notice")).toHaveText(
      "Published the change set.",
    );
    expect(sent.map((s) => s.path.split("/roadmap/")[1])).toEqual([
      "publish/preview",
      "publish",
      "reviewed",
    ]);
    const error = page.getByTestId("roadmap-error");
    if (fails)
      await expect(error).toHaveText(
        "Published, but not marked reviewed. Mark it reviewed on its own.",
      );
    else await expect(error).toHaveCount(0);
  });

test("what was written is not invited again when the page cannot be read after it (RE-40)", async ({
  page,
}) => {
  const opts = { rereadFails: true };
  await stub(page, opts);
  const { pending, preview } = await gatheringOn(page);
  const add = page.getByRole("form", { name: "Add an item" });
  await add.getByRole("combobox").selectOption("next");
  await add.getByLabel(/^Title/).fill("Instalments");
  await add.getByRole("button", { name: "Add the item" }).click();
  await expect(pending.getByTestId("pending-count")).toHaveText("Pending: 1");
  await page.getByRole("button", { name: "Publish it…" }).click();
  await preview.getByRole("button", { name: "Publish the change set" }).click();
  await page
    .getByRole("alertdialog")
    .getByRole("button", { name: "OK" })
    .click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Published the change set.",
  );
  await expect(
    page.getByText(
      "Your change was saved, but the page could not be read again. Reload it before you change anything else.",
    ),
  ).toBeVisible();
  // Shown from the publish's own answer, and nothing is left to send.
  await expect(page.getByTestId("placement-next")).toContainText("Instalments");
  await expect(pending.getByTestId("pending-count")).toHaveCount(0);
  // Leaving with typed text asks; reading again from the page keeps it.
  const vision = page
    .getByRole("form", { name: "The roadmap", exact: true })
    .getByLabel(/^Vision/);
  await vision.fill("Pay by phone");
  let asked = 0;
  page.once("dialog", (d) => {
    asked += 1;
    void d.dismiss();
  });
  await page.getByRole("link", { name: /back/i }).first().click();
  await expect.poll(() => asked).toBe(1);
  opts.rereadFails = false;
  const reload = page.getByRole("button", { name: "Reload the roadmap" });
  await reload.click();
  await expect(reload).toHaveCount(0);
  await expect(vision).toHaveValue("Pay by phone");
});

for (const part of ["form", "translation"])
  test(`what was saved from the ${part} is left without a question when the page cannot be read after it (RE-44)`, async ({
    page,
  }) => {
    await stub(page, { rereadFails: true });
    await page.goto(`/en-001/plans/${PID}/roadmap`);
    await settle(page);
    if (part === "translation")
      await page.getByTestId("translations").getByText("Item: Wallets").click();
    const form = page.getByRole("form", {
      name: part === "form" ? "The roadmap" : "Item: Wallets",
      exact: true,
    });
    const box = form.getByLabel(part === "form" ? /^Vision/ : /^Title/);
    await box.fill("Saved text");
    await form.getByRole("button", { name: /^Save the/ }).click();
    await expect(
      page.getByRole("button", { name: "Reload the roadmap" }),
    ).toBeVisible();
    const back = page.getByRole("link", { name: /back/i }).first();
    const asked: string[] = [];
    page.on("dialog", (d) => {
      asked.push(d.message());
      void d.dismiss();
    });
    // Text typed since the save is not saved, so it asks.
    await box.fill("Typed since");
    await back.click();
    await expect.poll(() => asked.length).toBe(1);
    // What was sent is saved, so it does not.
    await box.fill("Saved text");
    await back.click();
    await expect(page).toHaveURL(new RegExp(`/plans/${PID}$`));
    expect(asked).toHaveLength(1);
  });

test("leaving asks about text changed in an item's open editor, and not about an unchanged one (RE-46)", async ({
  page,
}) => {
  await stub(page);
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  await page
    .getByTestId("placement-now")
    .getByRole("listitem")
    .filter({ hasText: "Wallets" })
    .first()
    .getByRole("button", { name: "Change" })
    .click();
  const title = page
    .getByRole("form", { name: "Change “Wallets”" })
    .getByLabel(/^Title/);
  const back = page.getByRole("link", { name: /back/i }).first();
  let asked = 0;
  page.on("dialog", (d) => {
    asked += 1;
    void d.dismiss();
  });
  await title.fill("Wallets and cards");
  await back.click();
  await expect.poll(() => asked).toBe(1);
  await expect(title).toHaveValue("Wallets and cards");
  await title.fill("Wallets");
  await back.click();
  await expect(page).toHaveURL(new RegExp(`/plans/${PID}$`));
  expect(asked).toBe(1);
});

test("discarding gathered edits does not forget what was saved and not read back (RE-44)", async ({
  page,
}) => {
  await stub(page, { rereadFails: true });
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  await page.getByTestId("translations").getByText("Item: Wallets").click();
  const form = page.getByRole("form", { name: "Item: Wallets" });
  const box = form.getByLabel(/^Title/);
  await box.fill("Waledi");
  await form.getByRole("button", { name: "Save the translation" }).click();
  await expect(
    page.getByRole("button", { name: "Reload the roadmap" }),
  ).toBeVisible();
  const pending = page.getByTestId("pending");
  await pending
    .getByRole("checkbox", { name: "Gather my edits into one change set" })
    .check();
  const item = page
    .getByTestId("placement-now")
    .getByRole("listitem")
    .filter({ hasText: "Wallets" })
    .first();
  await item.getByRole("combobox", { name: "Move to" }).selectOption("next");
  await item.getByRole("button", { name: "Move", exact: true }).click();
  // The order of each of the two placements.
  await expect(pending.getByTestId("pending-count")).toHaveText("Pending: 2");
  await pending
    .getByRole("button", { name: "Discard the pending changes" })
    .click();
  await page
    .getByRole("alertdialog")
    .getByRole("button", { name: "OK" })
    .click();
  await expect(pending.getByTestId("pending-count")).toHaveCount(0);
  await expect(box).toHaveValue("Waledi");
  let asked = 0;
  page.on("dialog", (d) => {
    asked += 1;
    void d.dismiss();
  });
  await page.getByRole("link", { name: /back/i }).first().click();
  await expect(page).toHaveURL(new RegExp(`/plans/${PID}$`));
  expect(asked).toBe(0);
});

test("a field typed back while its save was on its way is sent, though the page could not be read again (RE-47)", async ({
  page,
}) => {
  const sent = await stub(page, { rereadFails: true });
  let answer = () => {};
  const held = new Promise<void>((done) => (answer = done));
  await page.route(/\/roadmap\/items\/b$/, async (route) => {
    await held;
    await route.fallback();
  });
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  await page
    .getByTestId("placement-now")
    .getByRole("listitem")
    .filter({ hasText: "Wallets" })
    .first()
    .getByRole("button", { name: "Change" })
    .click();
  const form = page.getByRole("form", { name: /^Change “Wallets/ });
  const save = form.getByRole("button", { name: "Save the item" });
  const asked = page.waitForRequest(/\/roadmap\/items\/b$/);
  await form.getByLabel(/^Title/).fill("Wallets and cards");
  await save.click();
  await asked;
  await form.getByLabel(/^Title/).fill("Wallets");
  answer();
  await expect(
    page.getByRole("button", { name: "Reload the roadmap" }),
  ).toBeVisible();
  await save.click();
  await expect(form).toHaveCount(0);
  expect(sent.map((s) => s.body)).toEqual([
    { title: "Wallets and cards" },
    { title: "Wallets" },
  ]);
});

test("the roadmap's form and a translation typed back after a save that was not read back are sent (RE-47)", async ({
  page,
}) => {
  const sent = await stub(page, { rereadFails: true });
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const vision = page.getByLabel(/^Vision/).first();
  const saveForm = page
    .locator("form")
    .filter({ has: vision })
    .first()
    .locator("button[type=submit]");
  await page.getByTestId("translations").getByText("Item: Wallets").click();
  const translation = page.getByRole("form", { name: "Item: Wallets" });
  const saveTranslation = translation.locator("button[type=submit]");
  for (const [box, button, texts] of [
    [vision, saveForm, ["Pay in one tap", "Pay in a tap"]],
    [translation.getByLabel(/^Title/), saveTranslation, ["Waledi", ""]],
  ] as const)
    for (const text of texts) {
      const before = sent.length;
      await box.fill(text);
      await button.click();
      await expect.poll(() => sent.length).toBe(before + 1);
      await expect(button).toBeEnabled();
    }
  expect(sent.map((s) => s.body)).toEqual([
    { vision: "Pay in one tap" },
    { vision: "Pay in a tap" },
    { title: "Waledi" },
    { title: "" },
  ]);
});

/** Discard the gathered edits, saying yes to the question. */
async function discardGathered(page: Page) {
  const pending = page.getByTestId("pending");
  await pending
    .getByRole("button", { name: "Discard the pending changes" })
    .click();
  await page
    .getByRole("alertdialog")
    .getByRole("button", { name: "OK" })
    .click();
  await expect(pending.getByTestId("pending-count")).toHaveCount(0);
}

test("text in an item's open editor stays when discarding moves the item back (RE-47)", async ({
  page,
}) => {
  await stub(page);
  const { itemIn } = await gatheringOn(page);
  const wallets = itemIn("now", "Wallets");
  await wallets.getByRole("combobox", { name: "Move to" }).selectOption("next");
  await wallets.getByRole("button", { name: "Move", exact: true }).click();
  await itemIn("next", "Wallets")
    .getByRole("button", { name: "Change" })
    .click();
  const about = page
    .getByRole("form", { name: "Change “Wallets”" })
    .getByLabel(/^What the work is/);
  await about.fill("Pay by phone");
  await discardGathered(page);
  await expect(
    page.getByTestId("placement-now").getByLabel(/^What the work is/),
  ).toHaveValue("Pay by phone");
});

test("text typed in an item's editor while its save is on its way stays (RE-47)", async ({
  page,
}) => {
  await stub(page);
  let answer = () => {};
  const held = new Promise<void>((done) => (answer = done));
  await page.route(/\/roadmap\/items\/b$/, async (route) => {
    await held;
    await route.fallback();
  });
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  await page
    .getByTestId("placement-now")
    .getByRole("listitem")
    .filter({ hasText: "Wallets" })
    .first()
    .getByRole("button", { name: "Change" })
    .click();
  const form = page.getByRole("form", { name: /^Change “Wallets/ });
  await form.getByLabel(/^Title/).fill("Wallets and cards");
  const asked = page.waitForRequest(/\/roadmap\/items\/b$/);
  await form.getByRole("button", { name: "Save the item" }).click();
  await asked;
  await form.getByLabel(/^What the work is/).fill("Pay by phone");
  answer();
  await expect(page.getByText("Saved “Wallets and cards”.")).toBeVisible();
  await expect(form.getByLabel(/^What the work is/)).toHaveValue(
    "Pay by phone",
  );
  await expect(form.getByLabel(/^Title/)).toHaveValue("Wallets and cards");
});

test("discarding an edit gathered over a save that was not read back returns to what was saved (RE-47)", async ({
  page,
}) => {
  await stub(page, { rereadFails: true });
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const pending = page.getByTestId("pending");
  const reload = page.getByRole("button", { name: "Reload the roadmap" });
  const vision = page.getByLabel(/^Vision/).first();
  const saveForm = page.locator("form").filter({ has: vision }).first();
  await vision.fill("Pay in one tap");
  await saveForm.locator("button[type=submit]").click();
  await expect(reload).toBeVisible();
  await page.getByTestId("translations").getByText("Item: Wallets").click();
  const form = page.getByRole("form", { name: "Item: Wallets" });
  const box = form.getByLabel(/^Title/);
  await box.fill("Waledi");
  await form.getByRole("button", { name: "Save the translation" }).click();
  await expect(form.getByRole("button")).toBeEnabled();
  await pending
    .getByRole("checkbox", { name: "Gather my edits into one change set" })
    .check();
  await vision.fill("Pay without a card");
  await saveForm.locator("button[type=submit]").click();
  await expect(pending.getByTestId("pending-count")).toHaveText("Pending: 1");
  await box.fill("Pyrsiau");
  await form.locator("button[type=submit]").click();
  await expect(pending.getByTestId("pending-count")).toHaveText("Pending: 2");
  await discardGathered(page);
  await expect(vision).toHaveValue("Pay in one tap");
  await expect(box).toHaveValue("Waledi");
  let asked = 0;
  page.on("dialog", (d) => {
    asked += 1;
    void d.dismiss();
  });
  await page.getByRole("link", { name: /back/i }).first().click();
  await expect(page).toHaveURL(new RegExp(`/plans/${PID}$`));
  expect(asked).toBe(0);
});

test("a translation of an item to be removed is discarded with the rest, and a colleague's is named after a put back (RE-40)", async ({
  page,
}) => {
  await stub(page, { translatedMeanwhile: "Waled" });
  const { pending, itemIn } = await gatheringOn(page);
  const summary = page.getByTestId("translations").getByText("Item: Wallets");
  const form = page.getByRole("form", { name: "Item: Wallets" });
  const box = form.getByLabel(/^Title/);
  const remove = () =>
    itemIn("now", "Wallets").getByRole("button", { name: "Remove" }).click();
  await summary.click();
  await box.fill("Waledi");
  await form.getByRole("button", { name: "Save the translation" }).click();
  await remove();
  await pending
    .getByRole("button", { name: "Discard the pending changes" })
    .click();
  await page
    .getByRole("alertdialog")
    .getByRole("button", { name: "OK" })
    .click();
  await summary.click();
  await expect(box).toHaveValue("");
  // Typed, waiting without a box, while a colleague saves another.
  await box.fill("Pyrsiau");
  await remove();
  await page.getByRole("button", { name: "Mark it reviewed today" }).click();
  await expect(page.getByTestId("roadmap-notice")).toHaveText(
    "Marked reviewed today.",
  );
  await page.getByRole("button", { name: "Put it back" }).click();
  await summary.click();
  await expect(box).toHaveValue("Pyrsiau");
  await expect(page.getByTestId("overtaken")).toContainText("“Waled”");
});

test("a translation typed for an item removed meanwhile is said to be dropped (RE-40)", async ({
  page,
}) => {
  await stub(page, { removedMeanwhile: "b" });
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  await page.getByTestId("translations").getByText("Item: Wallets").click();
  await page
    .getByRole("form", { name: "Item: Wallets" })
    .getByLabel(/^Title/)
    .fill("Waledi");
  await page.getByRole("button", { name: "Mark it reviewed today" }).click();
  await expect(page.getByTestId("overtaken")).toHaveText(
    "The translation you typed for “Wallets” was dropped, as that item is removed or is to be.",
  );
});

test("typed text that a colleague's save has overtaken is kept, and said (RE-40)", async ({
  page,
}) => {
  await stub(page, { visionMeanwhile: "Pay anywhere" });
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const own = page.getByRole("form", { name: "The roadmap", exact: true });
  await own.getByLabel(/^Vision/).fill("Pay by phone");
  await page.getByRole("button", { name: "Mark it reviewed today" }).click();
  const overtaken = page.getByTestId("overtaken");
  await expect(overtaken).toHaveText(
    "Vision: someone else saved “Pay anywhere” meanwhile. Your text is still in the box; saving it replaces theirs.",
  );
  await expect(own.getByLabel(/^Vision/)).toHaveValue("Pay by phone");
  await own.getByRole("button", { name: "Save the roadmap" }).click();
  await expect(overtaken).toHaveCount(0);
});

test("a direct save keeps what is typed in the other forms (RE-40)", async ({
  page,
}) => {
  await stub(page);
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const own = page.getByRole("form", { name: "The roadmap", exact: true });
  const tr = page.getByRole("form", { name: "The roadmap's own fields" });
  const notice = page.getByTestId("roadmap-notice");
  await own.getByLabel(/^Vision/).fill("Pay by phone");
  await tr.getByLabel(/^Vision/).fill("Talu â ffôn");
  await page.getByRole("button", { name: "Mark it reviewed today" }).click();
  await expect(notice).toHaveText("Marked reviewed today.");
  await expect(own.getByLabel(/^Vision/)).toHaveValue("Pay by phone");
  await expect(tr.getByLabel(/^Vision/)).toHaveValue("Talu â ffôn");
  await own.getByRole("button", { name: "Save the roadmap" }).click();
  await expect(notice).toHaveText("Saved the roadmap.");
  await expect(own.getByLabel(/^Vision/)).toHaveValue("Pay by phone");
  await expect(tr.getByLabel(/^Vision/)).toHaveValue("Talu â ffôn");
});

for (const locale of ["en-001", "cy-001"] as const)
  test(`the items say what order means, and a cancelled question gives focus back, in ${locale} (RE-40)`, async ({
    page,
  }) => {
    const sent = await stub(page);
    await page.goto(`/${locale}/plans/${PID}/roadmap`);
    await settle(page);
    await expect(
      page.locator("section[aria-labelledby=items-h]"),
    ).toMatchAriaSnapshot({ name: `roadmap-items-${locale}.aria.yml` });
    await page
      .locator("section[aria-labelledby=state-h] > .row button")
      .nth(1)
      .click();
    const publish = page
      .getByTestId("publish-preview")
      .getByRole("button")
      .first();
    const ask = page.getByRole("alertdialog");
    for (const cancel of ["button", "Escape"]) {
      await publish.focus();
      await publish.press("Enter");
      await expect(ask).toMatchAriaSnapshot({
        name: `roadmap-publish-question-${locale}.aria.yml`,
      });
      if (cancel === "Escape") await page.keyboard.press("Escape");
      else await ask.getByRole("button").first().press("Enter");
      await expect(ask).toHaveCount(0);
      await expect(publish).toBeFocused();
    }
    expect(sent).toHaveLength(1);
  });

test("an item opened again and typed in before its save is answered shows the rest as saved (AU-180)", async ({
  page,
}) => {
  await stub(page);
  await page.goto(`/en-001/plans/${PID}/roadmap`);
  await settle(page);
  const open = page
    .getByTestId("placement-now")
    .getByRole("listitem")
    .filter({ hasText: "Wallets" })
    .first()
    .getByRole("button", { name: "Change" });
  await open.click();
  const form = page.getByRole("form", { name: /^Change “Wallets/ });
  const phase = form.getByLabel(/^Phase/);
  const was = await phase.inputValue();
  await phase.fill("Pilot");
  const save = form.getByRole("button", { name: "Save the item" });
  await whileSaving(page, /\/roadmap\/items\/b$/, save, async () => {
    // Cancel waits for the answer, so the editor goes by opening another item.
    await page
      .getByRole("button", { name: "Change", exact: true })
      .first()
      .click();
    await open.click();
    await expect(phase).toHaveValue(was);
    await form.getByLabel(/^What the work is/).fill("Pay by phone");
  });
  await expect(form.getByLabel(/^What the work is/)).toBeFocused();
  await expect(phase).toHaveValue("Pilot");
  await expect(form.getByLabel(/^What the work is/)).toHaveValue(
    "Pay by phone",
  );
});
