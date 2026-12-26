<script lang="ts">
  import "../app.css";
  import type { Snippet } from "svelte";
  import { page } from "$app/state";
  import { onMount } from "svelte";
  import { browser } from "$app/env";
  import { goto } from "$app/navigation";
  import PickerBar, { DEFAULT_THEMES } from "@lilydesignsystem/svelte-picker-bar";
  import { ADDED_THEME_LABELS, offeredThemes } from "#lib/offered-themes.js";
  import type { ShareTarget } from "@lilydesignsystem/svelte-share-picker";
  import { href } from "#lib/href.js";
  import { choose, homeRoute, restoreChoice, shownLocale, siteDir, siteTag, t, topicRoute, type MessageKey } from "#lib/i18n.svelte.js";
  import {
    BRIEF_LOCALES,
    PATH_LOCALES,
    isPathLocale,
    DOC_PAGES,
    LOCALE_LABELS,
    REPO_URL,
    SITE_URL,
    isBriefLocale,
    isHomeLocale,
    briefsRoute,
    compareRoute,
    hasPage,
    pathRoute,
    productRoute,
    roleRoute,
    isRtl,
    langTag,
    topicSlug,
    type TopicKey,
  } from "#lib/site.js";
  import { browserChoices } from "#lib/browser-choices.js";
  import { serializeJsonLd, siteJsonLd, type FaqItem } from "#lib/jsonld.js";
  import {
    TEXT_SIZE_KEY,
    TIME_ZONE_KEY,
    keepPicked,
    nextChoice,
    readChoice,
    readValue,
    systemTheme,
    writeChoice,
  } from "#lib/choices.js";

  // The site uses the browser's light/dark setting, following it when it changes, unless the reader picked another
  // theme. Only what the reader picks is kept, in localStorage or cookies (#lib/choices.ts says why no picker is given
  // a storage key; PRIVACY.md tells readers). `matchMedia` is missing in very old browsers: then the theme is light
  // until picked.
  const darkQuery =
    browser && typeof window.matchMedia === "function" ? window.matchMedia("(prefers-color-scheme: dark)") : null;
  let browserTheme = $state(systemTheme(darkQuery?.matches ?? false));
  const choices = browser ? browserChoices() : null;
  // The time zone and text size the reader picked before, else none, so the picker makes its own guess (not stored).
  // Made once: each handler skips the picker's first report as it mounts, so it must not be remade on a re-render.
  const startZone = choices ? readValue(choices, TIME_ZONE_KEY) || undefined : undefined;
  const startSize = choices ? readValue(choices, TEXT_SIZE_KEY) || undefined : undefined;
  const onTimeZone = choices ? keepPicked(choices, TIME_ZONE_KEY) : undefined;
  const onTextSize = choices ? keepPicked(choices, TEXT_SIZE_KEY) : undefined;
  let themeChoice = $state(choices ? readChoice(choices) : "");
  const themeValue = $derived(themeChoice || browserTheme);
  $effect(() => {
    if (!darkQuery) return;
    const follow = () => {
      browserTheme = systemTheme(darkQuery.matches);
    };
    darkQuery.addEventListener("change", follow);
    return () => darkQuery.removeEventListener("change", follow);
  });
  function onThemeChange(slug: string) {
    const choice = nextChoice(slug, browserTheme);
    if (choice === themeChoice) return;
    themeChoice = choice;
    if (choices) writeChoice(choices, choice);
  }

  // Lily ships no third-party URLs: these are the UI's share destinations. SharePicker supplies the page's URL.
  const shareTargets: ShareTarget[] = $derived([
    {
      id: "email",
      label: t("share.email"),
      href: (url, title) => `mailto:?subject=${encodeURIComponent(title)}&body=${encodeURIComponent(url)}`,
      newTab: false,
    },
    {
      id: "linkedin",
      label: "LinkedIn",
      href: (url) => `https://www.linkedin.com/sharing/share-offsite/?url=${encodeURIComponent(url)}`,
    },
    {
      id: "reddit",
      label: "Reddit",
      href: (url, title) =>
        `https://www.reddit.com/submit?url=${encodeURIComponent(url)}&title=${encodeURIComponent(title)}`,
    },
    {
      id: "bluesky",
      label: "Bluesky",
      href: (url, title) => `https://bsky.app/intent/compose?text=${encodeURIComponent(`${title} ${url}`)}`,
    },
    {
      id: "mastodon",
      label: "Mastodon",
      href: (url, title) =>
        `https://mastodonshare.com/?text=${encodeURIComponent(title)}&url=${encodeURIComponent(url)}`,
    },
  ]);

  // Lily's seven steps, named in the site's language.
  const sizeLabels = $derived(
    Object.fromEntries(
      (["largest", "larger", "large", "normal", "small", "smaller", "smallest"] as const).map((s) => [
        s,
        t(`size.${s}`),
      ]),
    ),
  );

  // LocalePicker writes `lang` on its target as it mounts, and with no locale it would pick the first in the list, so
  // an English page would claim to be Welsh. This layout owns <html lang>: the picker writes to an element nobody sees.
  const localeSink = browser ? document.createElement("span") : undefined;

  let { children }: { children: Snippet } = $props();

  // The role-brief locale of this page (null on the English documents).
  const locale = $derived(page.data.locale ?? null);
  // The role and the compared product, by their en-001 names: a route segment is the locale's own word (LOC-2).
  const role = $derived<string | null>(page.data.role ?? null);
  const product = $derived<string | null>(page.data.product ?? null);

  // Keep <html lang dir> in step on client-side navigation; the prerendered HTML already carries them
  // (hooks.server.ts).
  $effect(() => {
    document.documentElement.lang = locale ? langTag(locale) : "en";
    document.documentElement.dir = locale && isRtl(locale) ? "rtl" : "ltr";
  });

  onMount(restoreChoice);

  // Arriving on a brief keeps the site in its language when the reader moves on to a document.
  $effect(() => {
    // A page-only locale (German, Spanish, French) has no site words of its own, so it does not become the choice.
    if (locale && isBriefLocale(locale)) choose(locale, false);
  });

  // The locale switcher opens the same brief (or the same list) in the chosen locale; on any other page the site's words
  // change and the reader stays where they are. The picker also reports the locale it shows when it starts: nothing to
  // do then.
  function switchLocale(code: string) {
    // The path to production also exists in locales with no briefs (German, Spanish, French): open it there, and keep
    // the site's own words in the last brief locale chosen (English if none).
    if (pathToProduction) {
      if (!isPathLocale(code) || code === page.data.locale) return;
      if (isBriefLocale(code)) choose(code, true);
      void goto(href(pathRoute(code)));
      return;
    }
    if (!isBriefLocale(code) || code === shownLocale()) return;
    choose(code, true);
    const target = peerRoute(code);
    if (target) void goto(href(target));
  }

  const isHome = $derived(page.route.id === "/" || page.route.id === "/[locale=home]");
  const topic = $derived<TopicKey | null>(page.data.topic ?? null);
  const pathToProduction = $derived(page.data.pathToProduction === true);

  // This page in another locale, or null where it has only the one version (the documents, the search page). Hindi has
  // no home page or topics: its briefs stand in for them.
  function peerRoute(code: string): string | null {
    // A page the other locale has not got yet (its folder is missing) falls back to the nearest list it does have.
    if (role) return hasPage(code, `for/${role}`) ? roleRoute(code, role) : briefsRoute(code);
    if (product) return hasPage(code, `compare/${product}`) ? productRoute(code, product) : hasPage(code, "compare") ? compareRoute(code) : briefsRoute(code);
    if (pathToProduction) return pathRoute(code);
    if (isHome) return isHomeLocale(code) ? `/${code}/` : briefsRoute(code);
    if (topic) return isHomeLocale(code) ? `/${code}/${topicSlug(code, topic)}/` : briefsRoute(code);
    return locale ? briefsRoute(code) : null;
  }

  const nav = $derived([
    { label: t("nav.home"), route: homeRoute() },
    { label: t("nav.benefits"), route: topicRoute("benefits") },
    { label: t("nav.features"), route: topicRoute("features") },
    { label: t("nav.comparisons"), route: topicRoute("comparisons") },
    { label: t("nav.tutorial"), route: topicRoute("tutorial") },
    { label: t("nav.briefs"), route: briefsRoute(shownLocale()) },
    { label: t("nav.path"), route: pathRoute(shownLocale()) },
    { label: t("nav.docs"), route: "/docs/" },
  ]);
  // The link picker adds each reference document.
  const reference = $derived(
    DOC_PAGES.filter((d) => d.slug !== "docs").map((d) => ({
      label: t(`nav.${d.slug}` as MessageKey),
      route: `/${d.slug}/`,
    })),
  );
  function current(route: string): boolean {
    const here = page.url.pathname;
    const target = href(route);
    if (route === briefsRoute(shownLocale())) return here.startsWith(target);
    if (route === topicRoute("comparisons") && hasPage(shownLocale(), "compare") && here.startsWith(href(compareRoute(shownLocale())))) return true;
    return here === target || here === new URL(target, page.url.href).pathname;
  }

  const links = $derived(
    [...nav, ...reference].map((item) => ({
      label: item.label,
      href: href(item.route),
      current: current(item.route),
    })),
  );

  const themesUrl = $derived(`${href("/")}assets/themes/`.replace(/\/{2,}assets/, "/assets"));
  const canonicalUrl = $derived(`${SITE_URL}${encodeURI(page.url.pathname)}`);
  const jsonLdScript = $derived(
    `<script type="application/ld+json">${serializeJsonLd(
      siteJsonLd({
        siteUrl: SITE_URL,
        repoUrl: REPO_URL,
        pathname: page.url.pathname,
        title: page.data.title ? `${page.data.title} · ${t("brand")}` : t("brand"),
        lang: locale ? langTag(locale) : "en",
        faq: page.data.faq as readonly FaqItem[] | undefined,
      }),
    )}<` + `/script>`,
  );
</script>

<svelte:head>
  <link rel="canonical" href={canonicalUrl} />
  {@html jsonLdScript}
  {#if role || isHome || topic || pathToProduction}
    {#each pathToProduction ? PATH_LOCALES : BRIEF_LOCALES as code (code)}
      {@const target = peerRoute(code)}
      {#if target}<link rel="alternate" hreflang={langTag(code)} href={href(target)} />{/if}
    {/each}
  {/if}
  {#if isHome}<link rel="alternate" hreflang="x-default" href={href("/")} />{/if}
</svelte:head>

<a class="skip" href="#main" lang={siteTag()} dir={siteDir()}>{t("skip")}</a>
<header class="site-header" lang={siteTag()} dir={siteDir()}>
  <a class="brand" href={href(homeRoute())}>{t("brand")}</a>
  <nav aria-label={t("nav.aria")}>
    <ul>
      {#each nav as item (item.route)}
        <li>
          <a href={href(item.route)} aria-current={current(item.route) ? "page" : undefined}>{item.label}</a>
        </li>
      {/each}
    </ul>
  </nav>
  <div class="pickers">
    <PickerBar
      {links}
      linkProps={{ navigate: (to: string) => void goto(to) }}
      searchProps={{ action: href("/search/"), navigate: (to: string) => void goto(to) }}
      messages={{
        link: t("picker.link"),
        search: t("picker.search"),
        searchInput: t("picker.searchInput"),
        searchSubmit: t("picker.searchSubmit"),
        theme: t("picker.theme"),
        locale: t("picker.locale"),
        timeZone: t("picker.timeZone"),
        textSize: t("picker.textSize"),
        share: t("picker.share"),
      }}
      {themesUrl}
      themes={offeredThemes(DEFAULT_THEMES)}
      themeProps={{
        themeLabels: ADDED_THEME_LABELS,
        // The picker keeps nothing itself (theme-picker 0.4.0 defaults to the `lily-theme` key and cookie, and "" turns
        // each off): this site keeps the reader's choice in #lib/choices, so a guess is never stored as a choice.
        storageKey: "",
        cookieName: "",
        // The value is the reader's choice, else the browser's light/dark setting (see the script above).
        value: themeValue,
        defaultValue: "light",
        onChange: onThemeChange,
      }}
      locales={pathToProduction ? [...PATH_LOCALES] : [...BRIEF_LOCALES]}
      localeProps={{
        value: pathToProduction ? page.data.locale : shownLocale(),
        localeLabels: LOCALE_LABELS,
        target: localeSink,
        applyDir: false,
        onChange: switchLocale,
      }}
      timeZoneProps={{
        locale: siteTag(),
        // The reader's earlier pick, else the picker's own guess from the browser, which is not stored.
        value: startZone,
        onChange: onTimeZone,
      }}
      textSizeProps={{
        sizeLabels,
        value: startSize,
        onChange: onTextSize,
      }}
      {shareTargets}
      shareProps={{
        title: page.data.title ? `${page.data.title} · ${t("brand")}` : t("brand"),
        copyLabel: t("share.copy"),
        copiedLabel: t("share.copied"),
        copyFailedLabel: t("share.copyFailed"),
      }}
    />
  </div>
</header>

<main id="main" tabindex="-1">{@render children()}</main>

<footer class="site-footer" lang={siteTag()} dir={siteDir()}>
  <p>
    {t("footer.lead")} <a href={REPO_URL}>{t("footer.link")}</a>.
    {#each t("footer.tail").split(/(\{\w+\})/) as part, i (i)}
      {#if part === "{dir}"}<code dir="ltr">project-portfolio-management.github.io/</code
        >{:else if part === "{tool}"}<code dir="ltr">git subtree</code>{:else}{part}{/if}
    {/each}
  </p>
  <p><a href={href("/privacy/")}>{t("nav.privacy")}</a></p>
  {#if t("footer.draft")}<p class="draft">{t("footer.draft")}</p>{/if}
</footer>

<style>
  /* The wrapper div in app.html: a class, not an inline style, for the CSP. */
  :global(.app-root) {
    display: contents;
  }
  .skip {
    position: absolute;
    inset-inline-start: 0.5rem;
    inset-block-start: -3rem;
    padding: 0.5rem 0.75rem;
    background: var(--mxi-color-primary);
    color: var(--mxi-color-primary-fg);
    border-radius: var(--mxi-radius);
    z-index: 50;
  }
  .skip:focus {
    inset-block-start: 0.5rem;
  }
  .site-header {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem 1.25rem;
    padding: 0.75rem 1.5rem;
    border-block-end: 1px solid var(--mxi-color-border);
    background: var(--mxi-color-surface);
  }
  .brand {
    font-weight: 700;
    color: var(--mxi-color-fg);
  }
  nav ul {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem 1rem;
    list-style: none;
    margin: 0;
    padding: 0;
  }
  nav a {
    display: inline-block;
    min-height: 24px;
    padding-block: 0.125rem;
  }
  nav a[aria-current="page"] {
    font-weight: 700;
    text-decoration: underline;
  }
  /* Lily PickerBar, as in the UI: the theme stylesheet styles the buttons and places each popup (CSS anchor
     positioning: do not set `top` or `inset-*` on a popup here), and this only lines the buttons up and sizes the
     popups. */
  .pickers {
    margin-inline-start: auto;
  }
  .pickers :global(.picker-bar) {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.375rem;
  }
  .pickers :global(.link-picker),
  .pickers :global(.search-picker),
  .pickers :global(.theme-picker),
  .pickers :global(.locale-picker),
  .pickers :global(.time-zone-picker),
  .pickers :global(.text-size-picker),
  .pickers :global(.share-picker) {
    display: inline-flex;
    align-items: center;
  }
  .pickers :global(.link-picker-button),
  .pickers :global(.search-picker-button),
  .pickers :global(.theme-picker-button),
  .pickers :global(.locale-picker-button),
  .pickers :global(.time-zone-picker-button),
  .pickers :global(.text-size-picker-button),
  .pickers :global(.share-picker-button) {
    box-sizing: border-box;
    width: 2.5rem;
    height: 2.5rem;
    margin: 0;
  }
  /* Lily's themes do not change a picker button on hover, so this does, in every theme. */
  .pickers :global(.link-picker-button:hover),
  .pickers :global(.search-picker-button:hover),
  .pickers :global(.theme-picker-button:hover),
  .pickers :global(.locale-picker-button:hover),
  .pickers :global(.time-zone-picker-button:hover),
  .pickers :global(.text-size-picker-button:hover),
  .pickers :global(.share-picker-button:hover) {
    background: var(--mxi-color-border);
  }
  .pickers :global(.link-picker-list),
  .pickers :global(.search-picker-panel),
  .pickers :global(.theme-picker-list),
  .pickers :global(.locale-picker-list),
  .pickers :global(.time-zone-picker-list),
  .pickers :global(.text-size-picker-list),
  .pickers :global(.share-picker-list) {
    z-index: 40;
    box-sizing: border-box;
    min-width: 0;
    width: max-content;
    max-width: calc(100vw - 2rem);
  }
  .pickers :global(.theme-picker-option),
  .pickers :global(.locale-picker-option),
  .pickers :global(.time-zone-picker-option),
  .pickers :global(.text-size-picker-option) {
    white-space: nowrap;
  }
  /* "Link copied" is a live region inside the share picker: in flow it would knock the button out of line. */
  .pickers :global(.share-picker-status) {
    position: absolute;
    inset-block-start: 100%;
    inset-inline-end: 1.5rem;
    z-index: 40;
    margin: 0.25rem 0 0;
    padding: 0.25rem 0.625rem;
    border-radius: var(--mxi-radius);
    background: var(--mxi-color-surface);
    border: 1px solid var(--mxi-color-border);
    font-size: 0.8125rem;
  }
  .pickers :global(.share-picker-status:empty) {
    display: none;
  }
  @media (max-width: 40rem) {
    .pickers {
      margin-inline-start: 0;
    }
    .pickers :global(.theme-picker-option),
    .pickers :global(.locale-picker-option),
    .pickers :global(.time-zone-picker-option),
    .pickers :global(.text-size-picker-option) {
      white-space: normal;
    }
  }
  main {
    max-width: 60rem;
    margin-inline: auto;
    padding: 1.5rem;
  }
  main:focus {
    outline: none;
  }
  .draft {
    font-style: italic;
  }
  .site-footer {
    max-width: 60rem;
    margin-inline: auto;
    padding: 1rem 1.5rem 2rem;
    color: var(--mxi-color-muted);
    font-size: 0.875rem;
    border-block-start: 1px solid var(--mxi-color-border);
  }
</style>
