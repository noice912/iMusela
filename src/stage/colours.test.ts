import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { PAINTS } from "./look";

// The stage's colours (stage.css) and the lyric looks laid over it (looks.css).
const css = ["./stage.css", "./looks.css"]
  .map((file) => readFileSync(new URL(file, import.meta.url), "utf8"))
  .join("\n");

/** Every innermost `selector { body }` of the stylesheet, keyframe steps too. */
function rules(): { selector: string; body: string }[] {
  return Array.from(css.replace(/\/\*[\s\S]*?\*\//g, "").matchAll(/([^{}]+)\{([^{}]*)\}/g), (match) => ({
    selector: match[1].trim(),
    body: match[2],
  }));
}

/** The keyframe steps of `@keyframes name`. */
function keyframes(name: string): string {
  const start = css.indexOf(`@keyframes ${name} {`);
  expect(start).toBeGreaterThanOrEqual(0);
  let depth = 0;
  for (let at = css.indexOf("{", start); at < css.length; at++) {
    if (css[at] === "{") depth++;
    if (css[at] === "}" && --depth === 0) return css.slice(start, at);
  }
  return css.slice(start);
}

/** Colours that are not the video's: hex, or rgb() other than shade (black). */
const FIXED = /#[0-9a-f]{3,8}\b|rgba?\((?!0, 0, 0[,)])[^)]*\)/gi;

describe("the lyrics' colours", () => {
  const lyric = rules().filter(
    ({ selector }) => /\.words[^,]*\.(hero|lead|tail|script)\b/.test(selector) || /^\.ghost\b/.test(selector),
  );

  it("are found", () => {
    expect(lyric.length).toBeGreaterThan(20);
  });

  it("all come from the video's colours, as they play, as the clock's do", () => {
    const fixed = lyric.flatMap(({ selector, body }) =>
      (body.match(FIXED) ?? []).map((colour) => `${selector}: ${colour}`),
    );
    for (const name of ["shine-buzz", "shine-shift"]) {
      for (const colour of keyframes(name).match(FIXED) ?? []) fixed.push(`@keyframes ${name}: ${colour}`);
    }
    expect(fixed).toEqual([]);
  });

  it("give every colour style something of the video's", () => {
    const missing = PAINTS.filter((paint) => paint !== "plain").filter(
      (paint) => !lyric.some(({ selector, body }) => selector.includes(`.paint-${paint} .hero`) && /var\(--(lyric|copper)/.test(body)),
    );
    expect(missing).toEqual([]);
  });

  it("are kept light enough to read, however dark the video", () => {
    for (const name of ["--lyric", "--lyric-2", "--lyric-pale", "--lyric-turn", "--lyric-far"]) {
      const declared = css.match(new RegExp(`\\n\\s*${name}: ([^;]+);`));
      expect(declared?.[1], name).toMatch(/max\(l, 0\.\d+\)/);
    }
  });
});

describe("animations", () => {
  it("defines each animation once: a second would quietly replace the first everywhere", () => {
    const names = Array.from(css.replace(/\/\*[\s\S]*?\*\//g, "").matchAll(/@keyframes\s+([\w-]+)/g), (match) => match[1]);
    const twice = names.filter((name, index) => names.indexOf(name) !== index);
    expect(twice).toEqual([]);
  });
});

describe("the svgs that only hold filters", () => {
  it("take no room and no clicks, over the rule that makes every svg fill its box", () => {
    const loose = rules().find((rule) => rule.selector === "body > svg");
    expect(loose).toBeDefined();
    expect(loose!.body).toMatch(/pointer-events:\s*none/);
    expect(loose!.body).toMatch(/width:\s*0/);
    expect(loose!.body).toMatch(/height:\s*0/);
  });
});
