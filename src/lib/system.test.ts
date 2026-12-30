import { describe, expect, it } from "vitest";
import { keyName, mainKey, otherKey } from "./system";

const ctrl = { ctrlKey: true, metaKey: false };
const command = { ctrlKey: false, metaKey: true };

describe("the key that makes a shortcut", () => {
  it("is Ctrl on Windows and Command on a Mac", () => {
    expect([mainKey(ctrl, false), mainKey(command, false)]).toEqual([true, false]);
    expect([mainKey(ctrl, true), mainKey(command, true)]).toEqual([false, true]);
    expect([otherKey(ctrl, true), otherKey(command, false)]).toEqual([true, true]);
  });
  it("is named as the keyboard has it", () => {
    expect(keyName("/ or Ctrl+F", true)).toBe("/ or ⌘F");
    expect(keyName("/ or Ctrl+F", false)).toBe("/ or Ctrl+F");
  });
});
