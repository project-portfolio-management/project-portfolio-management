import { expect, it } from "vitest";
import { numericValue } from "../../src/lib/row-of";

it("sorts by the signed value even when labels coincide and preserves text for missing amounts", () => {
  const column = numericValue<{ minutes: number | null; label: string }>(
    (row) => row.minutes,
    (row) => row.label,
  );
  for (const row of [
    { minutes: -61, label: "-1 h" },
    { minutes: -60, label: "-1 h" },
    { minutes: 0, label: "0 h" },
    { minutes: null, label: "nothing recorded" },
  ]) {
    const value = column.accessor(row);
    expect(value).toBe(row.minutes);
    expect(column.format(value, row)).toBe(row.label);
    expect(column.exportValue(row)).toBe(row.label);
  }
});
