// Schema.org JSON-LD markup for SEO and machine-readable project facts.
// Pure and dependency-free so both SvelteKit and `node --test` load it directly.

/** Matches the service and UI release version. */
export const SOFTWARE_VERSION = "0.4.4";

export const LICENSE_URLS = [
  "https://spdx.org/licenses/MIT.html",
  "https://spdx.org/licenses/Apache-2.0.html",
  "https://spdx.org/licenses/BSD-3-Clause.html",
  "https://spdx.org/licenses/GPL-2.0-only.html",
  "https://spdx.org/licenses/GPL-3.0-only.html",
  "https://spdx.org/licenses/OGL-UK-3.0.html",
  "https://spdx.org/licenses/CC-BY-SA-4.0.html",
] as const;

export type FaqItem = { question: string; answer: string };

/** Serialize JSON-LD safely inside a `<script type="application/ld+json">` element. */
export function serializeJsonLd(value: unknown): string {
  return JSON.stringify(value).replace(/</g, "\\u003c").replace(/>/g, "\\u003e").replace(/&/g, "\\u0026");
}

/** Build the Schema.org `@graph` for one page. */
export function siteJsonLd(args: {
  siteUrl: string;
  repoUrl: string;
  /** URL.pathname already carries the percent escapes of non-Latin slugs. */
  pathname: string;
  title: string;
  lang: string;
  faq?: readonly FaqItem[];
}): Record<string, unknown> {
  const pageUrl = `${args.siteUrl}${args.pathname}`;
  const orgId = `${args.siteUrl}/#organization`;
  const siteId = `${args.siteUrl}/#website`;
  const isFaq = Boolean(args.faq && args.faq.length > 0);
  const pageNode: Record<string, unknown> = {
    "@type": isFaq ? "FAQPage" : "WebPage",
    "@id": pageUrl,
    url: pageUrl,
    name: args.title,
    inLanguage: args.lang,
    isPartOf: { "@id": siteId },
  };
  if (isFaq && args.faq) {
    pageNode.mainEntity = args.faq.map((q) => ({
      "@type": "Question",
      name: q.question,
      acceptedAnswer: {
        "@type": "Answer",
        text: q.answer,
      },
    }));
  }
  return {
    "@context": "https://schema.org",
    "@graph": [
      {
        "@type": "Organization",
        "@id": orgId,
        name: "Project Portfolio Management",
        url: `${args.siteUrl}/`,
        sameAs: [args.repoUrl],
      },
      {
        "@type": "WebSite",
        "@id": siteId,
        url: `${args.siteUrl}/`,
        name: "Project Portfolio Management",
        publisher: { "@id": orgId },
        potentialAction: {
          "@type": "SearchAction",
          target: {
            "@type": "EntryPoint",
            urlTemplate: `${args.siteUrl}/search/?{search_term_string}`,
          },
          "query-input": "required name=search_term_string",
        },
      },
      {
        "@type": "SoftwareSourceCode",
        "@id": `${args.siteUrl}/#source`,
        name: "Project Portfolio Management",
        codeRepository: args.repoUrl,
        version: SOFTWARE_VERSION,
        programmingLanguage: ["Rust", "TypeScript", "Svelte", "SQL", "Swift", "Kotlin"],
        runtimePlatform: ["PostgreSQL 19", "Node.js 26"],
        license: [...LICENSE_URLS],
        author: { "@id": orgId },
      },
      {
        "@type": "SoftwareApplication",
        "@id": `${args.siteUrl}/#software`,
        name: "Project Portfolio Management",
        applicationCategory: "BusinessApplication",
        operatingSystem: "Linux, macOS, Web, iOS, iPadOS, Android",
        softwareVersion: SOFTWARE_VERSION,
        url: `${args.siteUrl}/`,
        downloadUrl: args.repoUrl,
        license: [...LICENSE_URLS],
        publisher: { "@id": orgId },
      },
      pageNode,
    ],
  };
}
