// RE-26, PR-8: the browser, the UI and the real service in one run: sign in, read the plans list, sign out; change a
// risk's score and read its history back after a reload; and a private plan that somebody else cannot read.
//
// What this shows that a stubbed spec cannot: the UI's client and the service agree on the wire. The plans below are
// created through the UI's own proxy (so the service really stores them, with the signed-in person's token) and then
// read back through the pages; if the service stopped sending a field a page reads, the page or a test fails.
//
// What it cannot show: any other screen, the mock Entra sign-in (the demonstration sign-in is the one the stack
// offers), load, or a real identity provider. The demonstration has one person to sign in as, and they are an
// administrator, so the person outside the private plan asks the service itself, not through the pages.
import {
  createHash,
  createPrivateKey,
  createPublicKey,
  sign,
} from "node:crypto";
import { test, expect, type Page } from "@playwright/test";
import { DEMO_SEED, pae } from "../../src/lib/server/demo-token";

const NAME = `Real-service check ${Date.now()}`;

test("sign in, read a plan created through the API, sign out", async ({
  page,
}) => {
  await page.goto("/en-001/signin");
  await page
    .getByRole("button", { name: "Sign in to the demonstration" })
    .click();
  await expect(page).toHaveURL(/\/en-001\/demo$/);
  await expect(page.getByRole("button", { name: "Sign out" })).toBeVisible();

  const created = await page.request.post("/api/proxy/api/plans", {
    // The proxy refuses a write whose Origin is not the app's, as a browser's would be.
    headers: { "accepts-version": "1.0", origin: new URL(page.url()).origin },
    data: { kind: "Project", name: NAME },
  });
  expect(created.status(), await created.text()).toBe(200);

  await page.goto("/en-001/plans");
  await expect(page.getByText(NAME).first()).toBeVisible();
  // The seeded portfolio is there too: the list is the service's, not a stub's.
  await expect(page.getByText("Signalling Renewal").first()).toBeVisible();

  await page.getByRole("button", { name: "Sign out" }).click();
  await expect(
    page.getByRole("banner").getByRole("link", { name: "Sign in" }),
  ).toBeVisible();
});

async function signIn(page: Page) {
  await page.goto("/en-001/signin");
  await page
    .getByRole("button", { name: "Sign in to the demonstration" })
    .click();
  await expect(page).toHaveURL(/\/en-001\/demo$/);
}

/** A write through the UI's proxy as the signed-in person; the answer's `pid`. */
async function send(
  page: Page,
  method: "post" | "put",
  path: string,
  data: object,
): Promise<string> {
  const answer = await page.request[method](`/api/proxy/api${path}`, {
    headers: { "accepts-version": "1.0", origin: new URL(page.url()).origin },
    data,
  });
  expect(answer.status(), await answer.text()).toBe(200);
  return ((await answer.json()) as { pid: string }).pid;
}

/** A token for a person with no attribute but writing, signed with the demonstration's published test key. */
function tokenOf(sub: string): string {
  const b64url = (b: Buffer) => b.toString("base64url");
  const der = Buffer.concat([
    Buffer.from("302e020100300506032b657004220420", "hex"),
    DEMO_SEED,
  ]);
  const key = createPrivateKey({ key: der, format: "der", type: "pkcs8" });
  const publicKey = createPublicKey(key)
    .export({ format: "der", type: "spki" })
    .subarray(-32);
  const now = Math.floor(Date.now() / 1000);
  const payload = Buffer.from(
    JSON.stringify({
      sub,
      email: "outsider@example.com",
      name: "Outside Person",
      iss: "authentication-service",
      aud: "main-x-service",
      iat: now,
      exp: now + 600,
      sid: "real-test",
      attrs: { access: ["write"] },
    }),
  );
  const footer = Buffer.from(
    JSON.stringify({
      kid: b64url(createHash("sha256").update(publicKey).digest()),
    }),
  );
  const header = Buffer.from("v4.public.");
  const signature = sign(
    null,
    pae(header, payload, footer, Buffer.alloc(0)),
    key,
  );
  return `v4.public.${b64url(Buffer.concat([payload, signature]))}.${b64url(footer)}`;
}

test("a risk's new score and the reason for it are there after a reload (PR-8)", async ({
  page,
}) => {
  await signIn(page);
  const plan = await send(page, "post", "/plans", {
    kind: "Project",
    name: `Risk check ${Date.now()}`,
  });
  await send(page, "post", `/plans/${plan}/risks`, {
    title: "Supplier fails",
    probability: 2,
    impact: 3,
  });
  const form = page.getByRole("region", {
    name: "Change the risk “Supplier fails”",
  });
  const open = async () => {
    await page.goto(`/en-001/plans/${plan}/governance`);
    await page.getByRole("button", { name: "Change: Supplier fails" }).click();
  };
  await open();
  await expect(form.getByRole("listitem")).toHaveText([/2 × impact 3 = 6\./]);
  await form.getByLabel("Impact (1 to 5)").fill("5");
  await form
    .getByLabel("Why the score changed (optional)")
    .fill("Only one bidder left");
  await form.getByRole("button", { name: "Save the risk" }).click();
  await expect(form.getByRole("status")).toHaveText(
    "The risk “Supplier fails” was saved.",
  );
  await open();
  await expect(form.getByRole("listitem")).toHaveText([
    /2 × impact 3 = 6\./,
    /2 × impact 5 = 10\.\s+Reason: Only one bidder left/,
  ]);
});

test("a person outside a private plan cannot read it (PR-8)", async ({
  page,
  request,
}) => {
  const api = process.env.PPM_REAL_API_URL;
  if (!api) throw new Error("PPM_REAL_API_URL: the service's own address");
  await signIn(page);
  const name = `Private check ${Date.now()}`;
  const plan = await send(page, "post", "/plans", { kind: "Project", name });
  const risk = await send(page, "post", `/plans/${plan}/risks`, {
    title: "Hidden",
    probability: 2,
    impact: 3,
  });
  const headers = {
    "accepts-version": "1.0",
    authorization: `Bearer ${tokenOf("00000000-0000-4000-8000-0000000000b7")}`,
  };
  const paths = ["", "/risks", `/risks/${risk}/scores`].map(
    (end) => `${api}/api/plans/${plan}${end}`,
  );
  // First that the person is let in at all: without this, a token the service refuses would pass for a hidden plan.
  for (const path of paths)
    expect((await request.get(path, { headers })).status(), path).toBe(200);
  const found = async () => {
    const listed = await request.get(
      `${api}/api/plans/search?q=${encodeURIComponent(name)}`,
      { headers },
    );
    expect(listed.status()).toBe(200);
    return listed.text();
  };
  // The search index follows the write a moment later.
  await expect.poll(found).toContain(plan);
  const closed = await page.request.put(`/api/proxy/api/plans/${plan}/access`, {
    headers: { "accepts-version": "1.0", origin: new URL(page.url()).origin },
    data: { private: true, members: [] },
  });
  expect(closed.status(), await closed.text()).toBe(200);
  for (const path of paths)
    expect((await request.get(path, { headers })).status(), path).toBe(404);
  expect(await found()).not.toContain(plan);
  // The person who closed it still reads it, and its risk, on the page.
  await page.goto(`/en-001/plans/${plan}/governance`);
  await expect(page.getByText("Hidden").first()).toBeVisible();
});
