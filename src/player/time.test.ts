import { describe, expect, it } from "vitest";
import { clock, fraction, fromFraction, lengthOrLeft, seekDigit, seekKey, seekTip, seekWheel, untilNextSecond } from "./time";

describe("the clock text", () => {
  it("shows minutes and two digits of seconds", () => {
    expect(clock(0)).toBe("0:00");
    expect(clock(999)).toBe("0:00");
    expect(clock(61_000)).toBe("1:01");
    expect(clock(599_999)).toBe("9:59");
    expect(clock(600_000)).toBe("10:00");
  });

  it("shows hours when there are any", () => {
    expect(clock(3_600_000)).toBe("1:00:00");
    expect(clock(3_725_000)).toBe("1:02:05");
  });

  it("shows nothing odd for a time that makes no sense", () => {
    expect(clock(-5)).toBe("0:00");
    expect(clock(Number.NaN)).toBe("0:00");
  });
});

describe("the seek line", () => {
  it("is how far through the song it is", () => {
    expect(fraction(30_000, 120_000)).toBe(0.25);
    expect(fraction(0, 120_000)).toBe(0);
  });

  it("never goes past either end", () => {
    expect(fraction(130_000, 120_000)).toBe(1);
    expect(fraction(-10, 120_000)).toBe(0);
  });

  it("is not there when the length is unknown", () => {
    expect(fraction(30_000, null)).toBeNull();
    expect(fraction(30_000, 0)).toBeNull();
    expect(fromFraction(0.5, null)).toBeNull();
    expect(fromFraction(0.5, 0)).toBeNull();
  });

  it("turns a place on the line back into a time", () => {
    expect(fromFraction(0.25, 120_000)).toBe(30_000);
    expect(fromFraction(1.4, 120_000)).toBe(120_000);
    expect(fromFraction(-0.2, 120_000)).toBe(0);
    expect(fromFraction(1 / 3, 100_000)).toBe(33_333);
  });
});

describe("waiting for the clock text to change", () => {
  it("waits until the next whole second", () => {
    expect(untilNextSecond(1_250)).toBe(750);
    expect(untilNextSecond(59_999)).toBe(1);
  });

  it("waits a whole second from a whole second", () => {
    expect(untilNextSecond(2_000)).toBe(1_000);
  });
});

describe("the length, or the time left", () => {
  it("shows the length, or what is still to go", () => {
    expect(lengthOrLeft(60_000, 200_000, false)).toBe("3:20");
    expect(lengthOrLeft(60_000, 200_000, true)).toBe("-2:20");
    expect(lengthOrLeft(200_000, 200_000, true)).toBe("-0:00");
    expect(lengthOrLeft(250_000, 200_000, true)).toBe("-0:00");
  });
});


describe("the seek line's tip", () => {
  it("says the time under the pointer", () => {
    expect(seekTip(0.5, 200_000)).toBe("Go to 1:40");
    expect(seekTip(0, 200_000)).toBe("Go to 0:00");
    expect(seekTip(1.4, 200_000)).toBe("Go to 3:20");
  });

  it("says nothing when the length is unknown", () => {
    expect(seekTip(0.5, null)).toBe("");
    expect(seekTip(0.5, 0)).toBe("");
  });
});

describe("keys on the seek line", () => {
  it("go back and on, and to the start", () => {
    expect(seekKey("ArrowRight", 60_000, 200_000)).toBe(65_000);
    expect(seekKey("ArrowLeft", 60_000, 200_000)).toBe(55_000);
    expect(seekKey("PageUp", 60_000, 200_000)).toBe(90_000);
    expect(seekKey("PageDown", 60_000, 200_000)).toBe(30_000);
    expect(seekKey("Home", 60_000, 200_000)).toBe(0);
  });

  it("stop at the ends", () => {
    expect(seekKey("ArrowLeft", 2_000, 200_000)).toBe(0);
    expect(seekKey("ArrowRight", 198_000, 200_000)).toBe(200_000);
  });

  it("leave other keys, and songs of unknown length, alone", () => {
    expect(seekKey("a", 60_000, 200_000)).toBeNull();
    expect(seekKey("toString", 60_000, 200_000)).toBeNull();
    expect(seekKey("ArrowRight", 60_000, null)).toBeNull();
  });
});

describe("number keys", () => {
  it("go to that tenth of the song", () => {
    expect(seekDigit("0", 200_000)).toBe(0);
    expect(seekDigit("1", 200_000)).toBe(20_000);
    expect(seekDigit("5", 200_000)).toBe(100_000);
    expect(seekDigit("9", 200_000)).toBe(180_000);
  });

  it("leave other keys, and songs of unknown length, alone", () => {
    expect(seekDigit("a", 200_000)).toBeNull();
    expect(seekDigit("10", 200_000)).toBeNull();
    expect(seekDigit("5", null)).toBeNull();
  });
});

describe("seekWheel", () => {
  it("goes on five seconds a notch turned up, back five a notch down", () => {
    expect(seekWheel(-100, 60_000, 200_000)).toBe(65_000);
    expect(seekWheel(200, 60_000, 200_000)).toBe(50_000);
  });
  it("waits for a whole notch, as a touchpad turns a little at a time", () => {
    expect(seekWheel(-40, 60_000, 200_000)).toBeNull();
  });
  it("stays within the song", () => {
    expect(seekWheel(-300, 198_000, 200_000)).toBe(200_000);
    expect(seekWheel(300, 2_000, 200_000)).toBe(0);
  });
  it("does nothing while the length is unknown", () => {
    expect(seekWheel(-100, 0, null)).toBeNull();
  });
});
