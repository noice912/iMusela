import { describe, expect, it } from "vitest";
import { keep, CLOCK_HIDDEN_KEY, recall } from "./remember";

function storage() {
  const kept = new Map<string, string>();
  return {
    getItem: (key: string) => kept.get(key) ?? null,
    setItem: (key: string, value: string) => void kept.set(key, value),
  };
}

describe("what the big screen remembers", () => {
  it("is off until kept", () => {
    expect(recall(storage(), CLOCK_HIDDEN_KEY)).toBe(false);
  });

  it("gives back what was kept last", () => {
    const kept = storage();
    keep(kept, CLOCK_HIDDEN_KEY, true);
    expect(recall(kept, CLOCK_HIDDEN_KEY)).toBe(true);
    keep(kept, CLOCK_HIDDEN_KEY, false);
    expect(recall(kept, CLOCK_HIDDEN_KEY)).toBe(false);
  });
});
