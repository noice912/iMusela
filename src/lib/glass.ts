// Glass that bends the light. A pane of real glass is flat in the middle and
// rounds off at its edges, and the rounded edge bends what is behind it in
// towards the middle, a little more for blue than for red. Each pane here gets
// its own lens, made to its size and corners: a map that says, for every point,
// how far the light there comes from (see lensMap), used by an SVG filter that
// the pane's CSS puts in its backdrop-filter as `var(--lens)`.

/** How a pane's edge bends the light. */
export interface LensShape {
  /** The pane's size and corner radius, in CSS pixels. */
  width: number;
  height: number;
  radius: number;
  /** How far in from the edge the glass is rounded. */
  bevel: number;
}

const NEUTRAL = 128;

/** The pane's rounded rectangle: how far `x`, `y` is inside its edge (less than
 *  nothing outside it), and which way is out from there. */
function edgeAt(shape: LensShape, x: number, y: number): { depth: number; out: [number, number] } {
  const { width, height } = shape;
  const radius = Math.min(shape.radius, width / 2, height / 2);
  const dx = x - width / 2;
  const dy = y - height / 2;
  const qx = Math.abs(dx) - (width / 2 - radius);
  const qy = Math.abs(dy) - (height / 2 - radius);
  const sx = Math.sign(dx) || 1;
  const sy = Math.sign(dy) || 1;
  if (qx > 0 && qy > 0) {
    // In a corner: out is away from the corner's middle.
    const away = Math.hypot(qx, qy);
    return { depth: radius - away, out: [(sx * qx) / away, (sy * qy) / away] };
  }
  const inside = radius - Math.max(qx, qy);
  return { depth: inside, out: qx > qy ? [sx, 0] : [0, sy] };
}

/**
 * The lens for `shape`, `across` x `down` points (the map may be smaller than
 * the pane; the filter stretches it). Each point is red, green, blue and alpha:
 * red and green say how far right and down the light there comes from, 128
 * meaning not at all, 255 the furthest. Flat glass, and anything outside the
 * pane, leaves the light where it is.
 */
export function lensMap(shape: LensShape, across: number, down: number): Uint8ClampedArray<ArrayBuffer> {
  const map = new Uint8ClampedArray(across * down * 4);
  const bevel = Math.max(1, shape.bevel);
  for (let row = 0; row < down; row++) {
    const y = ((row + 0.5) / down) * shape.height;
    for (let column = 0; column < across; column++) {
      const x = ((column + 0.5) / across) * shape.width;
      const at = (row * across + column) * 4;
      map[at + 2] = NEUTRAL;
      map[at + 3] = 255;
      const { depth, out } = edgeAt(shape, x, y);
      if (depth < 0 || depth >= bevel) {
        map[at] = NEUTRAL;
        map[at + 1] = NEUTRAL;
        continue;
      }
      // Steepest at the very edge, flat by the end of the bevel; the light
      // comes from further in, so what is behind seems drawn to the middle.
      const steep = (1 - depth / bevel) ** 2.2;
      map[at] = NEUTRAL - out[0] * steep * 127;
      map[at + 1] = NEUTRAL - out[1] * steep * 127;
    }
  }
  return map;
}

/** How a pane's glass is cut; anything left out is worked out from its size. */
export interface GlassOptions {
  /** How far in from the edge it is rounded, in CSS pixels. */
  bevel?: number;
  /** How far, at most, the light is bent, in CSS pixels. */
  bend?: number;
}

const SVG = "http://www.w3.org/2000/svg";
let lenses: SVGSVGElement | null = null;
let made = 0;

/** The hidden SVG that holds every pane's lens. */
function lensHolder(): SVGSVGElement {
  if (lenses?.isConnected) return lenses;
  lenses = document.createElementNS(SVG, "svg");
  lenses.setAttribute("width", "0");
  lenses.setAttribute("height", "0");
  lenses.setAttribute("aria-hidden", "true");
  lenses.style.position = "absolute";
  // No room on the page, whatever size a page's own styles give an svg.
  lenses.style.width = "0";
  lenses.style.height = "0";
  lenses.style.overflow = "hidden";
  lenses.style.pointerEvents = "none";
  document.body.append(lenses);
  return lenses;
}

function svg(name: string, attributes: Record<string, string | number>, parent: Element): SVGElement {
  const element = document.createElementNS(SVG, name);
  for (const [key, value] of Object.entries(attributes)) element.setAttribute(key, String(value));
  parent.append(element);
  return element;
}

/** The corner radius CSS gives `element`, in pixels. */
function cornerOf(element: HTMLElement, width: number, height: number): number {
  const radius = getComputedStyle(element).borderTopLeftRadius;
  const value = parseFloat(radius) || 0;
  return radius.endsWith("%") ? (value / 100) * Math.min(width, height) : value;
}

/** The map as a picture the filter can use. */
function picture(shape: LensShape): string {
  // The bending is smooth, so a large pane's map can be smaller than it.
  const fit = Math.min(1, 480 / Math.max(shape.width, shape.height));
  const across = Math.max(2, Math.round(shape.width * fit));
  const down = Math.max(2, Math.round(shape.height * fit));
  const canvas = document.createElement("canvas");
  canvas.width = across;
  canvas.height = down;
  const context = canvas.getContext("2d");
  if (!context) return "";
  context.putImageData(new ImageData(lensMap(shape, across, down), across, down), 0, 0);
  return canvas.toDataURL();
}

/** Writes the filter for one pane: the light bent by the lens, each colour a
 *  little differently, as glass splits white light at its edge. */
function cut(filter: SVGFilterElement, shape: LensShape, bend: number): void {
  filter.replaceChildren();
  const { width, height } = shape;
  for (const [key, value] of Object.entries({ x: 0, y: 0, width, height })) filter.setAttribute(key, String(value));
  const href = picture(shape);
  if (!href) return;
  svg("feImage", { href, x: 0, y: 0, width, height, preserveAspectRatio: "none", result: "lens" }, filter);
  const channels = [
    ["red", "1 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 1 0", 1],
    ["green", "0 0 0 0 0  0 1 0 0 0  0 0 0 0 0  0 0 0 1 0", 1.05],
    ["blue", "0 0 0 0 0  0 0 0 0 0  0 0 1 0 0  0 0 0 1 0", 1.1],
  ] as const;
  for (const [name, keep, more] of channels) {
    svg(
      "feDisplacementMap",
      { in: "SourceGraphic", in2: "lens", scale: bend * 2 * more, xChannelSelector: "R", yChannelSelector: "G", result: `${name}-bent` },
      filter,
    );
    svg("feColorMatrix", { in: `${name}-bent`, type: "matrix", values: keep, result: name }, filter);
  }
  svg("feComposite", { in: "red", in2: "green", operator: "arithmetic", k2: 1, k3: 1, result: "red-green" }, filter);
  svg("feComposite", { in: "red-green", in2: "blue", operator: "arithmetic", k2: 1, k3: 1 }, filter);
}

/**
 * Gives `element` a lens of its own, cut again whenever its size changes, and
 * sets `--lens` on it to the filter, for its backdrop-filter. Answers a way to
 * take it off.
 */
export function addGlass(element: HTMLElement, options: GlassOptions = {}): () => void {
  const filter = svg("filter", {
    id: `lens-${++made}`,
    filterUnits: "userSpaceOnUse",
    primitiveUnits: "userSpaceOnUse",
    "color-interpolation-filters": "sRGB",
  }, lensHolder()) as SVGFilterElement;
  let size = "";
  let wait: number | undefined;
  const recut = () => {
    // The size before any transform: the filter works on the pane as laid out.
    const width = element.offsetWidth;
    const height = element.offsetHeight;
    if (width === 0 || height === 0 || `${width}x${height}` === size) return;
    size = `${width}x${height}`;
    const radius = cornerOf(element, width, height);
    const bevel = options.bevel ?? Math.max(4, Math.min(30, Math.min(width, height) * 0.32));
    cut(filter, { width, height, radius, bevel }, options.bend ?? bevel * 0.75);
    element.style.setProperty("--lens", `url(#${filter.id})`);
  };
  const watch = new ResizeObserver(() => {
    window.clearTimeout(wait);
    // Not on every step of a pane growing: once it has settled.
    wait = window.setTimeout(recut, size ? 150 : 0);
  });
  watch.observe(element);
  // Cut now for a pane already laid out, without waiting for it to be drawn.
  recut();
  return () => {
    watch.disconnect();
    window.clearTimeout(wait);
    filter.remove();
    element.style.removeProperty("--lens");
  };
}
