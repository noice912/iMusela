// The emojis beside the lyrics, drawn as outlines in the song's colour.
// Windows' symbol font draws most of them as line art, stroked here in that
// colour; the newer ones it lacks are traced from the colour emoji by a filter
// that keeps only their edges, inside lines too. The colour is the page's
// --emoji-ink.

const SVG = "http://www.w3.org/2000/svg";
const TRACE_ID = "emoji-trace";
const VS15 = "\uFE0E";
const VS16 = /\uFE0F/g;

/** The emoji asked for in its text form, each part of a joined one too. */
export function asText(emoji: string): string {
  return emoji
    .replace(VS16, "")
    .split("\u200D")
    .map((part) => part + VS15)
    .join("\u200D");
}

const lineArt = new Map<string, boolean>();
let canvas: CanvasRenderingContext2D | null = null;

/** Whether the symbol font has line art for `emoji`: drawn in black, it comes
 *  out black, not in a colour emoji's colours, and not as nothing. */
function hasLineArt(emoji: string): boolean {
  const known = lineArt.get(emoji);
  if (known !== undefined) return known;
  canvas ??= Object.assign(document.createElement("canvas"), { width: 48, height: 48 }).getContext("2d", {
    willReadFrequently: true,
  });
  let answer = false;
  if (canvas) {
    canvas.clearRect(0, 0, 48, 48);
    canvas.font = '36px "Segoe UI Symbol"';
    canvas.textBaseline = "top";
    canvas.fillStyle = "#000";
    canvas.fillText(asText(emoji), 2, 2);
    const pixels = canvas.getImageData(0, 0, 48, 48).data;
    let ink = 0;
    let coloured = 0;
    for (let at = 0; at < pixels.length; at += 4) {
      if (pixels[at + 3] < 40) continue;
      ink += 1;
      const [r, g, b] = [pixels[at], pixels[at + 1], pixels[at + 2]];
      if (Math.max(r, g, b) - Math.min(r, g, b) > 40) coloured += 1;
    }
    answer = ink > 0 && coloured <= 5;
  }
  lineArt.set(emoji, answer);
  return answer;
}

/** The filter that traces an emoji's edges in --emoji-ink, put in the page once. */
function addTrace(): void {
  if (document.getElementById(TRACE_ID)) return;
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("aria-hidden", "true");
  svg.setAttribute("width", "0");
  svg.setAttribute("height", "0");
  svg.style.position = "absolute";
  // It only holds the filter: no room on the page and never in the way of a
  // click, whatever size a page's own styles give an svg.
  svg.style.width = "0";
  svg.style.height = "0";
  svg.style.overflow = "hidden";
  svg.style.pointerEvents = "none";
  // Colour edges inside the emoji (eyes, a mouth, petals) and its outer edge,
  // made solid, a little thicker, and filled with the ink.
  svg.innerHTML = `<filter id="${TRACE_ID}" x="-10%" y="-10%" width="120%" height="120%" color-interpolation-filters="sRGB">
<feConvolveMatrix in="SourceGraphic" order="3" kernelMatrix="-1 -1 -1 -1 8 -1 -1 -1 -1" preserveAlpha="true" result="up"/>
<feConvolveMatrix in="SourceGraphic" order="3" kernelMatrix="1 1 1 1 -8 1 1 1 1" preserveAlpha="true" result="down"/>
<feComposite in="up" in2="down" operator="arithmetic" k2="1" k3="1" result="inside"/>
<feColorMatrix in="inside" type="matrix" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  2 2 2 0 0" result="inside-ink"/>
<feConvolveMatrix in="SourceAlpha" order="3" kernelMatrix="-1 -1 -1 -1 8 -1 -1 -1 -1" preserveAlpha="false" result="edge"/>
<feComposite in="inside-ink" in2="edge" operator="arithmetic" k2="1" k3="2" result="ink"/>
<feComponentTransfer in="ink" result="sharp"><feFuncA type="linear" slope="2.5" intercept="-0.35"/></feComponentTransfer>
<feMorphology in="sharp" operator="dilate" radius="0.4" result="thick"/>
<feFlood style="flood-color: var(--emoji-ink)"/>
<feComposite in2="thick" operator="in"/>
</filter>`;
  document.body.append(svg);
}

/** An emoji to put beside a word: an <i class="emoji drawn"> of line art, or
 *  an <i class="emoji traced"> to be traced. Plain text only. */
export function emojiMark(emoji: string): HTMLElement {
  const mark = document.createElement("i");
  const drawn = hasLineArt(emoji);
  mark.className = drawn ? "emoji drawn" : "emoji traced";
  mark.textContent = drawn ? asText(emoji) : emoji;
  if (!drawn) addTrace();
  return mark;
}
