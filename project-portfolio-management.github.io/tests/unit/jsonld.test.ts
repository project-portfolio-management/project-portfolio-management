import assert from "node:assert/strict";
import { test } from "node:test";
import { LICENSE_URLS, SOFTWARE_VERSION, serializeJsonLd, siteJsonLd } from "../../src/lib/jsonld.ts";

test("serializeJsonLd escapes HTML-sensitive characters", () => {
  const out = serializeJsonLd({ text: "</script>&<tag>" });
  assert.equal(out.includes("<"), false);
  assert.equal(out.includes(">"), false);
  assert.equal(out.includes("&"), false);
  assert.deepEqual(JSON.parse(out), { text: "</script>&<tag>" });
});

test("siteJsonLd emits Organization, WebSite, SoftwareSourceCode, SoftwareApplication, and WebPage", () => {
  const ld = siteJsonLd({
    siteUrl: "https://project-portfolio-management.github.io",
    repoUrl: "https://github.com/project-portfolio-management/project-portfolio-management",
    pathname: "/en-001/",
    title: "Home",
    lang: "en-001",
  }) as {
    "@context": string;
    "@graph": Record<string, unknown>[];
  };
  assert.equal(ld["@context"], "https://schema.org");
  const types = ld["@graph"].map((n) => n["@type"]);
  assert.deepEqual(types, ["Organization", "WebSite", "SoftwareSourceCode", "SoftwareApplication", "WebPage"]);
  assert.equal(LICENSE_URLS.length, 7);
  const src = ld["@graph"][2]!;
  assert.equal(src.version, SOFTWARE_VERSION);
  assert.deepEqual(src.runtimePlatform, ["PostgreSQL 19", "Node.js 26"]);
  const serialized = JSON.stringify(ld).toLowerCase();
  assert.equal(serialized.includes("production-ready"), false);
  assert.equal(serialized.includes("quantum-safe"), false);
});

test("siteJsonLd emits FAQPage when FAQ items are provided", () => {
  const ld = siteJsonLd({
    siteUrl: "https://project-portfolio-management.github.io",
    repoUrl: "https://github.com/project-portfolio-management/project-portfolio-management",
    pathname: "/faq/",
    title: "FAQ",
    lang: "en",
    faq: [{ question: "What is a plan?", answer: "A recursive initiative record." }],
  }) as { "@graph": Record<string, unknown>[] };
  const pageNode = ld["@graph"][4]!;
  assert.equal(pageNode["@type"], "FAQPage");
  const entities = pageNode.mainEntity as Record<string, unknown>[];
  assert.equal(entities.length, 1);
  assert.equal(entities[0]!["@type"], "Question");
  assert.equal(entities[0]!.name, "What is a plan?");
});

test("the Chinese tutorial keeps its URL pathname encoded once", () => {
  const url = new URL("https://example.org/zh-cn/教程/?ref=home#start");
  const ld = siteJsonLd({
    siteUrl: url.origin,
    repoUrl: "https://example.org/repo",
    pathname: url.pathname,
    title: "教程",
    lang: "zh-CN",
  }) as { "@graph": Record<string, unknown>[] };
  const page = ld["@graph"].find((node) => node["@type"] === "WebPage");
  const expected = "https://example.org/zh-cn/%E6%95%99%E7%A8%8B/";
  assert.equal(page?.url, expected);
  assert.equal(page?.["@id"], expected);
});
