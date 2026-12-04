import { describe, expect, it } from "vitest";
import type { Palette, VideoTimeline } from "../lib/events";
import { frameAt, timelineAt, tintAt, tintCss } from "./tint";

const red: Palette = { primary: [230, 40, 40], secondary: [250, 120, 120] };
const green: Palette = { primary: [40, 200, 90], secondary: [140, 240, 170] };
const blue: Palette = { primary: [40, 90, 230], secondary: [130, 170, 250] };
const cover: Palette = { primary: [200, 150, 30], secondary: [240, 210, 120] };

describe("frameAt", () => {
  it("picks the frame nearest the video's place: a quarter, half or three quarters through", () => {
    expect(frameAt(0, 200)).toBe(0);
    expect(frameAt(74, 200)).toBe(0);
    expect(frameAt(76, 200)).toBe(1);
    expect(frameAt(124, 200)).toBe(1);
    expect(frameAt(126, 200)).toBe(2);
    expect(frameAt(400, 200)).toBe(2);
  });

  it("starts at the first frame when the length is not known yet", () => {
    expect(frameAt(30, 0)).toBe(0);
    expect(frameAt(30, Number.NaN)).toBe(0);
  });
});

describe("tintAt", () => {
  it("follows the video's colours as it plays", () => {
    const colours = [red, green, blue];
    expect(tintAt(colours, 10, 200, cover)).toBe(red);
    expect(tintAt(colours, 100, 200, cover)).toBe(green);
    expect(tintAt(colours, 190, 200, cover)).toBe(blue);
  });

  it("takes the nearest frame with a colour when the nearest has none", () => {
    expect(tintAt([red, null, blue], 100, 200, cover)).toBe(red);
    expect(tintAt([null, null, blue], 10, 200, cover)).toBe(blue);
  });

  it("falls back to the cover's colours without a video or any colour in it", () => {
    expect(tintAt([], 10, 200, cover)).toBe(cover);
    expect(tintAt([null, null, null], 10, 200, cover)).toBe(cover);
    expect(tintAt(undefined, 10, 200, null)).toBeNull();
  });
});

describe("tintCss", () => {
  it("writes both colours for the stylesheet", () => {
    expect(tintCss(red)).toEqual({ "--copper": "rgb(230 40 40)", "--copper-2": "rgb(250 120 120)" });
  });
});

describe("timelineAt", () => {
  const timeline: VideoTimeline = { every_ms: 2000, colours: [red, null, green, null, null, null, null, null, blue] };

  it("follows the video every frame, as it plays", () => {
    expect(timelineAt(timeline, 0.5, 30)).toBe(red);
    expect(timelineAt(timeline, 4.9, 30)).toBe(green);
    expect(timelineAt(timeline, 16.2, 30)).toBe(blue);
  });

  it("borrows the nearest frame with a colour, but not from far away", () => {
    expect(timelineAt(timeline, 2.4, 30)).toBe(red);
    expect(timelineAt(timeline, 6.1, 30)).toBe(green);
    expect(timelineAt(timeline, 11, 30)).toBeNull();
  });

  it("spreads frames over the video when they have no fixed spacing", () => {
    const spread: VideoTimeline = { every_ms: 0, colours: [red, green, blue] };
    expect(timelineAt(spread, 10, 90)).toBe(red);
    expect(timelineAt(spread, 50, 90)).toBe(green);
    expect(timelineAt(spread, 89, 90)).toBe(blue);
    expect(timelineAt(spread, 50, 0)).toBeNull();
  });

  it("comes before the three frames, which come before the cover", () => {
    expect(tintAt([blue, blue, blue], 0.5, 30, cover, timeline)).toBe(red);
    expect(tintAt([blue, blue, blue], 11, 30, cover, timeline)).toBe(blue);
    expect(tintAt(undefined, 11, 30, cover, timeline)).toBe(cover);
    expect(tintAt([blue], 11, 30, cover, null)).toBe(blue);
  });
});
