// The words of the widgets (Lily's packs): English and Welsh are the app's own, every other locale has a pack, and a regional locale
// uses its language's. No speaker has read the packs.
import { describe, expect, it } from "vitest";
import { hasOwnWidgetWords, packLabels } from "../../src/lib/lily-labels";
import { LOCALES, type Locale } from "../../src/lib/locales";

/** "All columns" in each pack, so that no locale is given another language's. */
const ALL_COLUMNS: Partial<Record<Locale, string>> = {
  "ar-001": "كل الأعمدة",
  "bn-001": "সব কলাম",
  "de-001": "Alle Spalten",
  "es-001": "Todas las columnas",
  "fr-001": "Toutes les colonnes",
  "hi-001": "सभी कॉलम",
  "id-001": "Semua kolom",
  "ja-001": "すべての列",
  "ko-001": "모든 열",
  "pt-001": "Todas as colunas",
  "ru-001": "Все столбцы",
  "vi-001": "Tất cả các cột",
  "zh-001": "所有列",
};

describe("the words of the widgets", () => {
  it("come from the app for English and Welsh, and from a pack for every other locale", async () => {
    const french = await packLabels("data-grid", "fr-001");
    for (const locale of LOCALES) {
      const labels = await packLabels("data-grid", locale);
      const own = ["en-001", "cy-001"].includes(locale);
      expect(hasOwnWidgetWords(locale), locale).toBe(own);
      if (own) expect(labels, locale).toEqual({});
      else
        expect(Object.keys(labels).sort(), locale).toEqual(
          Object.keys(french).sort(),
        );
    }
    expect(Object.keys(french).length).toBeGreaterThan(5);
  });
  it("are the language's own for a regional locale", async () => {
    const words = async (l: "de-de" | "de-001" | "zh-cn" | "zh-001") =>
      JSON.stringify(await packLabels("data-grid", l));
    expect(await words("de-de")).toBe(await words("de-001"));
    expect(await words("zh-cn")).toBe(await words("zh-001"));
    expect(await words("de-001")).not.toBe(await words("zh-001"));
  });
  it("are in the language of the locale", async () => {
    for (const [locale, words] of Object.entries(ALL_COLUMNS))
      expect(
        (await packLabels("data-grid", locale as Locale)).searchAllFields,
      ).toBe(words);
  });
});
