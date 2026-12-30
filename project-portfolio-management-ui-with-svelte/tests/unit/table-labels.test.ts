import { describe, expect, it } from "vitest";
import { exportLabels, searchAnnouncement } from "../../src/lib/table-labels";
import { i18n } from "../../src/lib/i18n.svelte";

describe("table-labels", () => {
  it("returns localized export/copy labels and announcements", () => {
    try {
      i18n.set("en-001");
      const labels = exportLabels();
      expect(labels.export).toBe("Export");
      expect(labels.exportCsv).toBe("CSV");
      expect(labels.exportTsv).toBe("TSV");
      expect(labels.exportExcel).toBe("Excel");
      expect(labels.copy).toBe("Copy");
      expect(labels.copyFailed).toBe("Could not copy to the clipboard");
      expect(labels.exportAnnouncement("csv", 12, "plans.csv")).toContain("12");
      expect(labels.exportAnnouncement("csv", 12, "plans.csv")).toContain(
        "plans.csv",
      );
      expect(labels.copyAnnouncement(5)).toContain("5");
      expect(searchAnnouncement(3, 10)).toContain("3");
      expect(searchAnnouncement(3, 10)).toContain("10");
    } finally {
      i18n.set("en-001");
    }
  });
});
