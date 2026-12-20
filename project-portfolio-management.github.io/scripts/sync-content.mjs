#!/usr/bin/env node
// Copy the repository documents this site shows into src/content/docs.json, so the site builds on its own once
// `git subtree` has exported this directory (the exported repository has no ../README.md to read).
//
//   node scripts/sync-content.mjs           rewrite src/content/docs.json from the monorepo
//   node scripts/sync-content.mjs --check   exit 1 if src/content/docs.json differs from the monorepo files
//
// Run from the monorepo only (it reads the parent directory). The list of documents is here and nowhere else:
// src/lib/site.ts reads the paths back out of the JSON.
import { readFileSync, writeFileSync, readdirSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

/**
 * The names of the folders in `dir`, sorted: a file in it (`.locale-peer-id`, `sitemap.xml`) is not a page.
 * @param {string} dir
 */
function folderNames(dir) {
  return readdirSync(dir, { withFileTypes: true })
    .filter((e) => e.isDirectory())
    .map((e) => e.name)
    .sort();
}

const SITE = join(dirname(fileURLToPath(import.meta.url)), "..");
const ROOT = join(SITE, "..");
const OUT = join(SITE, "src", "content", "docs.json");
const TOPICS_OUT = join(SITE, "src", "content", "topics.json");

// The documents, by repository path. The role briefs are every locales/<locale>/for/<role>/index.md.
const DOCS = [
  "index.md",
  "README.md",
  "INSTALL.md",
  "PRIVACY.md",
  "docs/faq/index.md",
  "operations/wpm-bridge.md",
  "spec/index.md",
  "skills/project-portfolio-management-skill/SKILL.md",
];

function briefs() {
  const out = [];
  for (const locale of folderNames(join(ROOT, "locales"))) {
    const forFolder = folder(locale, "for");
    const forDir = join(ROOT, "locales", locale, forFolder);
    if (!existsSync(forDir)) continue;
    for (const role of folderNames(forDir)) {
      const p = `locales/${locale}/${forFolder}/${role}/index.md`;
      if (existsSync(join(ROOT, p))) out.push(p);
    }
  }
  return out;
}

/** @param {string} path */
function subdirectories(path) {
  return existsSync(join(ROOT, path)) ? folderNames(join(ROOT, path)) : [];
}

function localeDirectories() {
  return folderNames(join(ROOT, "locales"));
}

/**
 * Every folder that has a `.locale-peer-id`, by locale: `{ locale: { <en-001 folder>: <this locale's folder> } }`, both relative to
 * `locales/<locale>`. A folder may have a different name in each language (the owner's rule: its name is in the locale's own
 * language and script), so a page is found through its peer id, never by comparing names. The folders of the topics themselves
 * (`topics/<topic>`) are left out: `renderTopics` keys those. The `topics` folder is in.
 * @returns {Record<string, Record<string, string>>}
 */
function pageTable() {
  /** @param {string} locale @returns {Map<string, string>} */
  const folders = (locale) => {
    const base = join(ROOT, "locales", locale);
    /** @type {Map<string, string>} */
    const out = new Map();
    /** @param {string} rel */
    const walk = (rel) => {
      for (const name of folderNames(rel ? join(base, rel) : base)) {
        const r = rel ? `${rel}/${name}` : name;
        const idFile = join(base, r, ".locale-peer-id");
        if (existsSync(idFile)) out.set(readFileSync(idFile, "utf8").trim(), r);
        walk(r);
      }
    };
    walk("");
    return out;
  };
  const english = folders("en-001");
  /** @type {Record<string, Record<string, string>>} */
  const pages = {};
  for (const locale of localeDirectories()) {
    const mine = folders(locale);
    /** @type {Record<string, string>} */
    const entry = {};
    for (const [id, key] of english) {
      if (key.startsWith("topics/")) continue;
      const rel = mine.get(id);
      if (rel) entry[key] = rel;
    }
    pages[locale] = entry;
  }
  return pages;
}
const PAGES = pageTable();

/**
 * The folder of an en-001 folder (`key`, for example `for/chief-executive-officer`) in `locale`, relative to the locale: its
 * translated path, or the English one where the locale has no such folder.
 * @param {string} locale @param {string} key
 */
function folder(locale, key) {
  return PAGES[locale]?.[key] ?? key;
}

/** The locale home pages, the topic pages, the product comparisons and the path-to-production pages. */
function sitePages() {
  const out = [];
  for (const locale of localeDirectories()) {
    if (existsSync(join(ROOT, `locales/${locale}/index.md`))) out.push(`locales/${locale}/index.md`);
    const topicsFolder = folder(locale, "topics");
    const compareFolder = folder(locale, "compare");
    const pathFolder = folder(locale, "path-to-production");
    for (const slug of subdirectories(`locales/${locale}/${topicsFolder}`))
      out.push(`locales/${locale}/${topicsFolder}/${slug}/index.md`);
    for (const slug of subdirectories(`locales/${locale}/${compareFolder}`))
      out.push(`locales/${locale}/${compareFolder}/${slug}/index.md`);
    if (existsSync(join(ROOT, `locales/${locale}/${pathFolder}/index.md`))) out.push(`locales/${locale}/${pathFolder}/index.md`);
  }
  return out;
}

/**
 * Each locale's slug for each topic, keyed by the en-001 slug. Slugs differ by locale, so "this page in locale X" is
 * found through the byte-identical .locale-peer-id of the same topic, never by comparing names.
 */
function renderTopics() {
  /** @type {(locale: string, slug: string) => string} */
  const peer = (locale, slug) =>
    readFileSync(join(ROOT, `locales/${locale}/${folder(locale, "topics")}/${slug}/.locale-peer-id`), "utf8");
  const canonical = new Map(subdirectories("locales/en-001/topics").map((slug) => [peer("en-001", slug), slug]));
  /** @type {Record<string, Record<string, string>>} */
  const locales = {};
  for (const locale of localeDirectories()) {
    const slugs = subdirectories(`locales/${locale}/${folder(locale, "topics")}`);
    if (slugs.length === 0) continue;
    /** @type {Record<string, string>} */
    const entry = {};
    for (const slug of slugs) {
      const key = canonical.get(peer(locale, slug));
      if (!key) throw new Error(`no en-001 peer for locales/${locale}/${folder(locale, "topics")}/${slug}`);
      entry[key] = slug;
    }
    locales[locale] = entry;
  }
  return JSON.stringify({ locales, compare: subdirectories("locales/en-001/compare"), pages: PAGES }, null, 2) + "\n";
}

function render() {
  /** @type {Record<string, string>} */
  const files = {};
  for (const p of [...DOCS, ...briefs(), ...sitePages()]) files[p] = readFileSync(join(ROOT, p), "utf8");
  return (
    JSON.stringify(
      { generated: "by scripts/sync-content.mjs from the monorepo; do not edit by hand", files },
      null,
      2,
    ) + "\n"
  );
}

if (!existsSync(join(ROOT, "locales")) || !existsSync(join(ROOT, "spec", "index.md"))) {
  console.error("sync-content: run this inside the monorepo (the parent directory has no locales/ or spec/)");
  process.exit(2);
}
const text = render();
const topics = renderTopics();
if (process.argv.includes("--check")) {
  const current = existsSync(OUT) ? readFileSync(OUT, "utf8") : "";
  const currentTopics = existsSync(TOPICS_OUT) ? readFileSync(TOPICS_OUT, "utf8") : "";
  if (current !== text || currentTopics !== topics) {
    console.error("src/content/docs.json is stale: run `pnpm run sync` (node scripts/sync-content.mjs)");
    process.exit(1);
  }
  console.log("src/content/docs.json is current");
} else {
  writeFileSync(OUT, text);
  writeFileSync(TOPICS_OUT, topics);
  console.log(`wrote src/content/docs.json (${Object.keys(JSON.parse(text).files).length} documents)`);
}
