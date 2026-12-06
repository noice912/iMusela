import { describe, expect, it } from "vitest";
import { asText } from "./outline";

describe("an emoji asked for as line art", () => {
  it("asks for the text form of a single emoji", () => {
    expect(asText("🔥")).toBe("🔥\uFE0E");
  });

  it("drops the colour form it was written with", () => {
    expect(asText("❤️")).toBe("❤\uFE0E");
    expect(asText("🌧️")).toBe("🌧\uFE0E");
  });

  it("asks for the text form of each part of a joined emoji", () => {
    expect(asText("🧑‍🚀")).toBe("🧑\uFE0E\u200D🚀\uFE0E");
  });
});
