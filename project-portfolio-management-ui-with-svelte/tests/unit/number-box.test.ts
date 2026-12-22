import { describe, expect, it } from "vitest";
import { numberIn, numberOrLeftOut } from "../../src/lib/number-box";

describe("what a number box holds", () => {
  it("is the number typed, 0 included", () => {
    expect(numberIn(5)).toBe(5);
    expect(numberIn(0)).toBe(0);
    expect(numberIn(-2.5)).toBe(-2.5);
    expect(numberOrLeftOut(0)).toBe(0);
  });

  it("is nothing once emptied, before it is typed in, and for what is not a number", () => {
    for (const empty of [null, undefined, Number.NaN, Infinity]) {
      expect(numberIn(empty)).toBeNull();
      expect(numberOrLeftOut(empty)).toBeUndefined();
    }
  });
});
