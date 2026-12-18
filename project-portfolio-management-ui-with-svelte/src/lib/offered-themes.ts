// The themes the header's picker offers: the picker bar's own list, and the themes the installed
// @lilydesignsystem/themes ships that the list does not have yet (it has 67, themes 0.15.0 and later 74). A theme the
// list gains later is not offered twice. The e2e tests compare the result with the stylesheets in the package.

/** Themes in `@lilydesignsystem/themes` 0.16.0 that `@lilydesignsystem/svelte-picker-bar` 0.12.0 leaves out. */
export const ADDED_THEMES = [
  "argentina-poncho",
  "australia-health-design-system",
  "australia-new-south-wales-design-system",
  "australia-queensland-government-design-system",
  "italy-designers-italia",
  "united-arab-emirates-aegov-design-system",
  "united-nations",
];

/** The names of added themes that reading the slug as words gets wrong. Proper names, not translated. */
export const ADDED_THEME_LABELS: Record<string, string> = {
  "united-arab-emirates-aegov-design-system":
    "United Arab Emirates AEGOV Design System",
};

/** Every theme to offer, each once; the picker sorts them by the name shown. */
export const offeredThemes = (builtIn: readonly string[]): string[] => [
  ...new Set([...builtIn, ...ADDED_THEMES]),
];
