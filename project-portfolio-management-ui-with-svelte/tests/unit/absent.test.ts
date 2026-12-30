import { describe, expect, it } from "vitest";
import { ApiError } from "../../src/lib/api/client";
import { isAbsent, moduleOff } from "../../src/lib/absent";

describe("absent and moduleOff (CQ-19)", () => {
  it("treats only 404 and 403 ApiErrors as absent", () => {
    expect(isAbsent(new ApiError(404, "Not found"))).toBe(true);
    expect(isAbsent(new ApiError(403, "Forbidden"))).toBe(true);
    expect(isAbsent(new ApiError(401, "Unauthorized"))).toBe(false);
    expect(isAbsent(new ApiError(500, "Server error"))).toBe(false);
    expect(isAbsent(new Error("network down"))).toBe(false);
    expect(isAbsent(null)).toBe(false);
  });

  it("recognizes 404 module_disabled and nothing else as moduleOff", () => {
    expect(
      moduleOff(new ApiError(404, "Disabled", { code: "module_disabled" })),
    ).toBe(true);
    expect(moduleOff(new ApiError(404, "Missing", { code: "not_found" }))).toBe(
      false,
    );
    expect(moduleOff(new ApiError(404, "Missing"))).toBe(false);
    expect(
      moduleOff(new ApiError(403, "Denied", { code: "module_disabled" })),
    ).toBe(false);
    expect(moduleOff(new Error("boom"))).toBe(false);
  });
});
