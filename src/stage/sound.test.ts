import { describe, expect, it } from "vitest";
import { bandHz, dbOf, dragBand, eqFilters, hzLabel, hzOf, response, xOf, yOf } from "./sound";

const tenBands = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000].map((hz) => ({ hz, db: 0 }));

describe("the Sound sheet's curve", () => {
  it("is flat with no filters, and moved by the preamp alone", () => {
    for (const hz of [20, 100, 1000, 20000]) expect(response([], 0, hz)).toBe(0);
    expect(response([], -3, 440)).toBe(-3);
  });

  it("reads a peaking filter's gain at its centre and nothing far from it", () => {
    const peak = [{ kind: "peaking" as const, hz: 1000, db: 6, q: 1 }];
    expect(response(peak, 0, 1000)).toBeCloseTo(6, 2);
    expect(Math.abs(response(peak, 0, 20))).toBeLessThan(0.1);
  });

  it("lifts everything below a low shelf and everything above a high one", () => {
    const low = [{ kind: "low-shelf" as const, hz: 100, db: 12, q: 0.7071 }];
    expect(response(low, 0, 20)).toBeGreaterThan(11);
    expect(Math.abs(response(low, 0, 10000))).toBeLessThan(0.1);
    const high = [{ kind: "high-shelf" as const, hz: 6000, db: 8, q: 0.7071 }];
    expect(response(high, 0, 20000)).toBeGreaterThan(7);
    expect(Math.abs(response(high, 0, 50))).toBeLessThan(0.1);
  });

  it("adds the filters together", () => {
    const two = [
      { kind: "peaking" as const, hz: 1000, db: 3, q: 1 },
      { kind: "peaking" as const, hz: 1000, db: 3, q: 1 },
    ];
    expect(response(two, 0, 1000)).toBeCloseTo(6, 2);
  });
});

describe("where the curve is drawn", () => {
  it("runs from 20 Hz at the left to 20 kHz at the right, evenly by octave", () => {
    expect(xOf(20, 1000)).toBe(0);
    expect(xOf(20000, 1000)).toBeCloseTo(1000, 6);
    expect(xOf(200, 1000)).toBeCloseTo(1000 / 3, 6);
    expect(hzOf(xOf(1234, 700), 700)).toBeCloseTo(1234, 6);
  });

  it("puts +24 dB at the top, 0 in the middle and -24 at the bottom", () => {
    expect(yOf(24, 300)).toBe(0);
    expect(yOf(0, 300)).toBe(150);
    expect(yOf(-24, 300)).toBe(300);
    expect(dbOf(yOf(7.5, 300), 300)).toBeCloseTo(7.5, 6);
  });

  it("names frequencies the short way", () => {
    expect(hzLabel(32)).toBe("32");
    expect(hzLabel(31.5)).toBe("31.5");
    expect(hzLabel(1000)).toBe("1k");
    expect(hzLabel(1250)).toBe("1.25k");
    expect(hzLabel(16000)).toBe("16k");
  });

  it("says a band's centre in hertz or kilohertz", () => {
    expect(bandHz(32)).toBe("32 Hz");
    expect(bandHz(1497)).toBe("1.5 kHz");
    expect(bandHz(20000)).toBe("20 kHz");
  });
});

describe("dragging a band", () => {
  const size = { width: 1000, height: 300 };

  it("moves its centre and gain to where it is dragged, in whole hertz", () => {
    const moved = dragBand(tenBands, 5, xOf(1100.4, 1000), yOf(6, 300), size);
    expect(moved[5]).toEqual({ hz: 1100, db: 6 });
    expect(moved[4]).toEqual(tenBands[4]);
    expect(tenBands[5]).toEqual({ hz: 1000, db: 0 });
  });

  it("stops a hertz short of its neighbours and inside the ends", () => {
    expect(dragBand(tenBands, 1, 0, 150, size)[1].hz).toBe(33);
    expect(dragBand(tenBands, 1, 1000, 150, size)[1].hz).toBe(124);
    expect(dragBand(tenBands, 0, -50, 150, size)[0].hz).toBe(20);
    expect(dragBand(tenBands, 9, 2000, 150, size)[9].hz).toBe(20000);
  });

  it("keeps the gain between -24 and +24 dB", () => {
    expect(dragBand(tenBands, 3, xOf(250, 1000), -100, size)[3].db).toBe(24);
    expect(dragBand(tenBands, 3, xOf(250, 1000), 900, size)[3].db).toBe(-24);
  });

  it("rounds the gain to a tenth of a decibel", () => {
    expect(dragBand(tenBands, 3, xOf(250, 1000), yOf(3.14159, 300), size)[3].db).toBe(3.1);
  });
});

describe("the bands as filters", () => {
  it("gives a peaking filter for each band not at 0 dB", () => {
    const bands = tenBands.map((band, index) => (index === 2 ? { ...band, db: 4 } : band));
    expect(eqFilters("ten", bands, [])).toEqual([{ kind: "peaking", hz: 125, db: 4, q: 1 }]);
  });

  it("gives the third-octave bands at their own width", () => {
    const gains = new Array(31).fill(0);
    gains[17] = -2;
    expect(eqFilters("thirty-one", tenBands, gains)).toEqual([{ kind: "peaking", hz: 1000, db: -2, q: 4.32 }]);
  });
});
