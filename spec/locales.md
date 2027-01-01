# Locales

> **Source of truth for locale naming, the URL scheme and how a locale is chosen.**
> The supported set is `LOCALES` in
> [`project-portfolio-management-ui-with-svelte/src/lib/locales.ts`](../project-portfolio-management-ui-with-svelte/src/lib/locales.ts);
> this chapter says what the rules are, the code and its tests enforce them.
> Requirement text: [NFR-4 and NFR-4a](07-non-functional-requirements.md).

## 1. Naming

Every locale is `<language>-<region>`, **lowercase and hyphenated**: `en-001`, `cy-001`,
`de-de`, `zh-cn`. `-001` is the UN M.49 code for "world" and stands for a language with no
regional variant. This one form is used everywhere a locale is named: URL prefixes,
`<html lang>`, the remembered-choice cookie and storage key, string-catalogue keys, and any
directory or file stem that is named for a locale.

- **A bare two-letter code is not a locale.** `en` is never a URL prefix, a directory or a
  file. `/en/plans` is an ordinary unprefixed path: it gains the reader's own locale prefix
  like any other bare path and then finds no page. There is **no forwarding** from `/en/…`
  to `/en-001/…` (removed 2026-10-07).
- **No `locales/en/` directory exists, or may.** Interface strings live in the UI's
  `src/lib/i18n.svelte.ts` and `i18n-pages*.ts`, keyed by these codes; any locale directory or
  file is named `<language>-<region>`.
- **`/locales` holds documents, not interface strings (WW-1.19).** `locales/<code>/for/<role>/index.md`
  are the reader guides for eleven roles (chief executive, legal, security, …), in ten
  **document locales**: `ar-001`, `cy-001`, `cy-gb`, `en-001`, `en-gb`, `en-gb-oxendict`, `en-us`,
  `hi-001`, `hi-in`, `zh-001`, `zh-cn`. That set is not the interface's (§2): five are regional
  document variants (British, Oxford and US English, Welsh and Hindi with a region) the interface
  does not have. Every interface locale now has the home page, the four topics, the eleven reader
  guides and the path to production (`locales/<code>/path-to-production/index.md`, machine-written, each a draft labelled unreviewed). The
  English guides name the applicable data-protection law and treat the UK NHS DTAC as one worked
  example; the Welsh, Hindi and Chinese guides were not updated to match on 2026-10-31 and still
  name UK GDPR and the DTAC alone (a recorded gap).
- **The site's pages are documents too (GP-4).** `locales/<code>/index.md` and
  `locales/<code>/topics/<slug>/index.md`, for the eight English, Welsh and Mandarin locales, feed the GitHub Pages site,
  and `locales/<code>/compare/<product>/index.md` its product comparisons (so far `en-001` only; LOC-4 translates them). A folder's
  name is per locale, in the locale's own language and script (topics already; the role, comparison and path-to-production folders
  are LOC-3); every folder's `.locale-peer-id` says which folders are the same page. See [the site's spec](github-pages-site.md).
- `tests/unit/locale-names.test.ts` fails the build if a bare two-letter locale directory or
  file appears, or if a locale directory holds a badly named entry.

## 2. Supported locales

Ten, sorted by code (the picker shows them in this order):

| Code | Language | Direction |
|---|---|---|
| `ar-001` | Arabic | right-to-left |
| `ar-dz` | Arabic (Algeria; copy of `ar-001`, not edited for regional usage) | right-to-left |
| `ar-eg` | Arabic (Egypt; copy of `ar-001`, not edited for regional usage) | right-to-left |
| `bn-001` | Bengali (world; copy of `bn-bd`, machine-written, not reviewed) | left-to-right |
| `bn-bd` | Bengali (Bangladesh; machine-written, not reviewed) | left-to-right |
| `bn-in` | Bengali (India; copy of `bn-bd`, not edited for regional usage) | left-to-right |
| `cy-001` | Welsh | left-to-right |
| `da-001` | Danish (world; machine-written, not reviewed; folder names in Danish) | left-to-right |
| `de-001` | German (world; copy of `de-de`, machine-written, not reviewed; folder names in German) | left-to-right |
| `de-at` | German (Austria; copy of `de-de`, not edited for regional usage) | left-to-right |
| `de-de` | German (Germany; machine-written, not reviewed; folder names in German) | left-to-right |
| `en-001` | English (world) — the default and the source of truth for strings | left-to-right |
| `es-001` | Spanish (world; copy of `es-mx`, machine-written, not reviewed; folder names in Spanish) | left-to-right |
| `es-es` | Spanish (Spain; copy of `es-mx` with light vocabulary edits, machine-written, not reviewed; folder names in Spanish) | left-to-right |
| `es-mx` | Spanish (Mexico; machine-written, not reviewed; folder names in Spanish) | left-to-right |
| `fr-001` | French (world; copy of `fr-fr`, machine-written, not reviewed; folder names in French) | left-to-right |
| `fr-ca` | French (Canada; copy of `fr-fr` with light vocabulary edits, machine-written, not reviewed; folder names in French) | left-to-right |
| `fr-fr` | French (France; machine-written, not reviewed; folder names in French) | left-to-right |
| `hi-001` | Hindi | left-to-right |
| `id-001` | Indonesian (world; copy of `id-id`, machine-written, not reviewed) | left-to-right |
| `id-id` | Indonesian (Indonesia; machine-written, not reviewed) | left-to-right |
| `id-my` | Indonesian (Malaysia; copy of `id-id`, not edited for regional usage) | left-to-right |
| `it-001` | Italian (world; copy of `it-it`, machine-written, not reviewed; folder names in Italian) | left-to-right |
| `it-it` | Italian (Italy; machine-written, not reviewed; folder names in Italian) | left-to-right |
| `ja-001` | Japanese (world; copy of `ja-jp`, machine-written, not reviewed) | left-to-right |
| `ja-jp` | Japanese (Japan; machine-written, not reviewed) | left-to-right |
| `ko-001` | Korean (world; copy of `ko-kr`, machine-written, not reviewed) | left-to-right |
| `ko-kr` | Korean (South Korea; machine-written, not reviewed) | left-to-right |
| `nl-001` | Dutch (world; copy of `nl-nl`, machine-written, not reviewed) | left-to-right |
| `nl-nl` | Dutch (Netherlands; machine-written, not reviewed) | left-to-right |
| `pt-001` | Portuguese (world; copy of `pt-br`, machine-written, not reviewed) | left-to-right |
| `pt-br` | Portuguese (Brazil; machine-written, not reviewed) | left-to-right |
| `pt-pt` | Portuguese (Portugal; copy of `pt-br` with light vocabulary and spelling edits, not reviewed by a speaker) | left-to-right |
| `ru-001` | Russian (world; copy of `ru-ru`, machine-written, not reviewed) | left-to-right |
| `ru-by` | Russian (Belarus; copy of `ru-ru`, not edited for regional usage) | left-to-right |
| `ru-ru` | Russian (Russia; machine-written, not reviewed) | left-to-right |
| `sv-001` | Swedish (world; copy of `sv-se`, machine-written, not reviewed) | left-to-right |
| `sv-se` | Swedish (Sweden; machine-written, not reviewed) | left-to-right |
| `sw-001` | Swahili (world; copy of `sw-tz`, machine-written, not reviewed) | left-to-right |
| `sw-tz` | Swahili (Tanzania; machine-written, not reviewed) | left-to-right |
| `ur-001` | Urdu (world; machine-written, not reviewed; folder names in Urdu script) | right-to-left |
| `vi-001` | Vietnamese (world; copy of `vi-vn`, machine-written, not reviewed) | left-to-right |
| `vi-vn` | Vietnamese (Vietnam; machine-written, not reviewed) | left-to-right |
| `zh-001` | Chinese (world) | left-to-right |
| `zh-cn` | Chinese (China) | left-to-right |
| `zh-tw` | Chinese (Taiwan, Traditional; OpenCC `s2twp` from zh-cn, machine-written, not reviewed) | left-to-right |

The Arabic locales and `ur-001` are right-to-left (`RTL_LOCALES`, keyed by base language). The static shell carries the right `lang` and
`dir` before any script runs, and the layout keeps `document.documentElement.dir` in step.

To add one: extend `LOCALES`, add its entry to `LOCALE_LABELS` (written in that language) and
add a full catalogue to `STRINGS`. A parity test requires every catalogue to have exactly
the English keys, no more and no fewer.

## 3. URLs

Every app page is served under its locale prefix: `/en-001/plans`, `/cy-001/plans/{pid}`.
The root is `/<locale>` (no trailing slash). The routes themselves are not moved: the
universal `reroute` hook strips a supported prefix before route matching, while `url`,
links and `page.url` keep it. A path whose first segment is not a supported locale is
**bare**. Unlocalized paths are `/api/…`, `/_app/…`, `/assets/…`, `/.well-known/…`,
`/favicon.svg`, `/robots.txt` and `/sitemap.xml`.

## 4. Choosing a locale for a bare URL

For a bare GET (the root `/`, a bookmark, the magic-link email) the reader's locale is, in
order:

1. the **remembered choice** — the `locale` cookie (server; `HttpOnly`, as page scripts do not read it) or
   `mxi.case.locale` in `localStorage` (client), set whenever a localized page is served or the picker is used;
2. the browser's language — `Accept-Language` on the server; `navigator.languages`, then
   `navigator.language`, in the client;
3. `en-001`.

A browser language resolves to the **nearest supported locale**: an exact match first
(`de-DE` or `de_DE` → `de-de`), otherwise the first supported locale of the same language
(`cy-GB` → `cy-001`, `de-AT` → `de-001`, `es-MX` → `es-001`); a language with none
(`ja-JP`) falls through to the next rule. Case, hyphen and underscore are ignored.
`q`-values are honoured and `q=0` refuses a tag. The redirect is temporary (302 on the
server, 307 client-side) and keeps the query string; a non-GET is not redirected. A path
that already names a locale is never redirected, and the **URL decides what is shown**: the
remembered choice only picks the locale for a bare URL.

Covered by `tests/unit/{locales,hooks}.test.ts` and `tests/e2e/root-locale.spec.ts`.

## 5. Not the same thing: the language of the data

A plan's `in_language` is the language its **content** is written in. It is a free **BCP 47
tag** (`en`, `en-GB`, `cy`), validated for shape by the API (`validation.rs`) and carried
verbatim in the DTO. It is not a UI locale and is not constrained to the ten above or to the
`<language>-<region>` form. Text in any language is Unicode-correct end to end, and the
matcher folds with NFKC and preserves diacritics (NFR-4).

## 6. The sitemap

`/sitemap.xml` lists every fixed page once per locale, with `hreflang` alternates for all ten
and an `x-default` pointing at `en-001` (BCP 47 form: `en`, `de-DE`, `zh-CN`). Pages whose
path names a record (`[pid]`), sign-in and token pages and `/api` are not listed.
