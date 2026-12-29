import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { alternatesForRoute, briefsRoute, hreflangTag, renderSitemapXml, roleRoute, topicSlug } from "../../src/lib/site.ts";

describe("sitemap hreflang alternates (LOC-5)", () => {
  it("maps locale codes to hreflang tags and excludes en-gb-oxendict", () => {
    assert.equal(hreflangTag("en-001"), "en");
    assert.equal(hreflangTag("zh-cn"), "zh-CN");
    assert.equal(hreflangTag("cy-gb"), "cy-GB");
    assert.equal(hreflangTag("en-gb-oxendict"), null);
  });

  it("emits xhtml:link alternates and x-default for localized topic and brief routes", () => {
    const enTutorial = `/en-001/${topicSlug("en-001", "tutorial")}/`;
    const zhTutorial = `/zh-cn/${topicSlug("zh-cn", "tutorial")}/`;
    const oxTutorial = `/en-gb-oxendict/${topicSlug("en-gb-oxendict", "tutorial")}/`;
    const enBriefs = briefsRoute("en-001");
    const cyBriefs = briefsRoute("cy-001");
    const enCro = roleRoute("en-001", "chief-risk-officer");
    const cyCro = roleRoute("cy-001", "chief-risk-officer");

    const all = [enTutorial, zhTutorial, oxTutorial, enBriefs, cyBriefs, enCro, cyCro];
    const alts = alternatesForRoute(zhTutorial, new Set(all));
    assert.deepEqual(
      alts.map((a) => a.hreflang),
      ["en", "zh-CN", "x-default"],
    );
    assert.equal(alts.find((a) => a.hreflang === "x-default")?.route, enTutorial);

    const xml = renderSitemapXml([zhTutorial, cyBriefs, cyCro], all);
    assert.match(xml, /xmlns:xhtml="http:\/\/www\.w3\.org\/1999\/xhtml"/);
    assert.match(xml, new RegExp(`hreflang="zh-CN" href="https://project-portfolio-management\\.github\\.io${encodeURI(zhTutorial)}"`));
    assert.match(xml, new RegExp(`hreflang="x-default" href="https://project-portfolio-management\\.github\\.io${encodeURI(enTutorial)}"`));
    assert.match(xml, new RegExp(`hreflang="cy" href="https://project-portfolio-management\\.github\\.io${encodeURI(cyCro)}"`));
    assert.doesNotMatch(xml, /oxendict/);
  });

  it("omits xhtml namespace for unlocalized sitemaps", () => {
    const xml = renderSitemapXml(["/", "/docs/"]);
    assert.doesNotMatch(xml, /xmlns:xhtml/);
    assert.match(xml, /<url><loc>https:\/\/project-portfolio-management\.github\.io\/docs\/<\/loc><\/url>/);
  });

  it("XML-escapes special characters in sitemap URLs", () => {
    const xml = renderSitemapXml(["/docs/?a=1&b=2<x>\"y\""]);
    assert.match(xml, /&amp;b=2/);
    assert.doesNotMatch(xml, /<x>/);
  });
});
