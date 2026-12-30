import { afterEach, describe, expect, it } from "vitest";
import { GET } from "../../src/routes/sitemap.xml/+server";

describe("GET /sitemap.xml", () => {
  const prev = process.env.PUBLIC_SITE_URL;
  afterEach(() => {
    if (prev === undefined) delete process.env.PUBLIC_SITE_URL;
    else process.env.PUBLIC_SITE_URL = prev;
  });

  it("uses PUBLIC_SITE_URL when valid and sets XML and cache headers", async () => {
    process.env.PUBLIC_SITE_URL = "https://ppm.example.org/ignored/path";
    const res = await GET({
      url: new URL("http://127.0.0.1:4173/sitemap.xml"),
    } as Parameters<typeof GET>[0]);
    expect(res.status).toBe(200);
    expect(res.headers.get("content-type")).toBe(
      "application/xml; charset=utf-8",
    );
    expect(res.headers.get("cache-control")).toBe("public, max-age=3600");
    const xml = await res.text();
    expect(xml).toContain("<urlset");
    expect(xml).toContain("https://ppm.example.org/");
    expect(xml).not.toContain("/ignored/path");
    expect(xml).not.toContain("127.0.0.1");
  });

  it("falls back to request origin when PUBLIC_SITE_URL is unset or invalid", async () => {
    delete process.env.PUBLIC_SITE_URL;
    const res = await GET({
      url: new URL("https://fallback.example.org/sitemap.xml"),
    } as Parameters<typeof GET>[0]);
    const xml = await res.text();
    expect(xml).toContain("https://fallback.example.org/");

    process.env.PUBLIC_SITE_URL = "not-a-url";
    const res2 = await GET({
      url: new URL("https://fallback.example.org/sitemap.xml"),
    } as Parameters<typeof GET>[0]);
    expect(await res2.text()).toContain("https://fallback.example.org/");
  });
});
