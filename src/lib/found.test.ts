import { describe, expect, it } from "vitest";
import { nothingFound } from "./found";

describe("an empty search", () => {
  it("says nothing was found", () => {
    expect(nothingFound(0)).toBe("Nothing found");
  });

  it("says when Safe mode left the songs out", () => {
    expect(nothingFound(1)).toBe("Safe mode hid the 1 song found (explicit)");
    expect(nothingFound(7)).toBe("Safe mode hid the 7 songs found (explicit)");
  });
});
