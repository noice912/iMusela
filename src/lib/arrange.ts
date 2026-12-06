// Arranging a page: every part of it can be moved and resized, and where it
// was put is kept for next time. A part's place is how far it moved from
// where the page puts it, and how many times its own size it is; the page's
// CSS adds them with the `translate` and `scale` properties (see arrange.css),
// so nothing the page does with `transform` is disturbed.

import "./arrange.css";

/** Where a part is: moved `x`, `y` in the page's own units, and `size` times as big. */
export interface Place {
  x: number;
  y: number;
  size: number;
}

/** Each part's place, by its name; a part not in it is where the page puts it. */
export type Layout = Record<string, Place>;

/** Where the page puts a part. */
export const HOME: Place = { x: 0, y: 0, size: 1 };
export const MIN_SIZE = 0.4;
export const MAX_SIZE = 3;
/** Far enough to put a part anywhere on any screen, and no further. */
const FURTHEST = 4000;
/** How much one press of + or - sizes a part. */
const SIZE_STEP = 1.05;

const clamp = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));
const number = (value: unknown): value is number => typeof value === "number" && Number.isFinite(value);

/** A place made safe: within bounds. */
function bounded(place: Place): Place {
  return {
    x: clamp(place.x, -FURTHEST, FURTHEST),
    y: clamp(place.y, -FURTHEST, FURTHEST),
    size: clamp(place.size, MIN_SIZE, MAX_SIZE),
  };
}

/** The layout kept as `text`, for the parts named; anything else is dropped. */
export function readLayout(text: string | null, names: readonly string[]): Layout {
  let kept: unknown;
  try {
    kept = JSON.parse(text ?? "{}");
  } catch {
    return {};
  }
  if (typeof kept !== "object" || kept === null || Array.isArray(kept)) return {};
  const layout: Layout = {};
  for (const name of names) {
    const place = (kept as Record<string, unknown>)[name] as Partial<Place> | undefined;
    if (place && number(place.x) && number(place.y) && number(place.size)) {
      layout[name] = bounded({ x: place.x, y: place.y, size: place.size });
    }
  }
  return layout;
}

/** The layout as text to keep, leaving out the parts that are where the page puts them. */
export function writeLayout(layout: Layout): string {
  const moved = Object.entries(layout).filter(([, place]) => !isHome(place));
  return JSON.stringify(Object.fromEntries(moved));
}

export function isHome(place: Place): boolean {
  return place.x === 0 && place.y === 0 && place.size === 1;
}

/** `place` moved by what the pointer moved on screen, `dx` and `dy`, at `unit` screen pixels to a page unit. */
export function movedBy(place: Place, dx: number, dy: number, unit: number): Place {
  return bounded({ ...place, x: place.x + dx / unit, y: place.y + dy / unit });
}

/** `place` resized as its corner went from `from` to `to` away from its middle. */
export function sizedBy(place: Place, from: number, to: number): Place {
  if (from <= 0) return place;
  return bounded({ ...place, size: place.size * (to / from) });
}

/** `place` moved or resized by a key: the arrows move it (ten at a time with
 *  Shift), + and - size it. Null for any other key. */
export function nudged(place: Place, key: string, shift: boolean): Place | null {
  const step = shift ? 10 : 1;
  const moves: Record<string, [number, number]> = {
    ArrowLeft: [-step, 0],
    ArrowRight: [step, 0],
    ArrowUp: [0, -step],
    ArrowDown: [0, step],
  };
  if (key in moves) {
    const [dx, dy] = moves[key];
    return bounded({ ...place, x: place.x + dx, y: place.y + dy });
  }
  if (key === "+" || key === "=") return bounded({ ...place, size: place.size * SIZE_STEP });
  if (key === "-" || key === "_") return bounded({ ...place, size: place.size / SIZE_STEP });
  return null;
}

// ---- On the page ---------------------------------------------------------------

/** A part of the page that can be arranged. */
export interface Part {
  name: string;
  /** What the frame around it says, in a word or two. */
  label: string;
  element: HTMLElement;
  /** Where the part can be seen, when that is less than its element's box
   *  (the albums' element covers the whole screen; only their covers show).
   *  The frame is drawn there. Null when nothing of it shows. */
  seen?: () => DOMRect | null;
}

/** The order frames are stacked in: each frame's z-index, by name, the
 *  smallest on top, so a big part's frame never hides a small one's. */
export function stacking(areas: ReadonlyMap<string, number>): Map<string, number> {
  const biggestFirst = [...areas.entries()].sort((a, b) => b[1] - a[1]);
  return new Map(biggestFirst.map(([name], at) => [name, at + 1]));
}

export interface ArrangeOptions {
  parts: Part[];
  /** Where the layout is kept, and under which key. */
  storage: Pick<Storage, "getItem" | "setItem">;
  key: string;
  /** Screen pixels to one of the page's own units (the big screen is drawn
   *  at 1920 x 1080 and scaled to the monitor). */
  unit?: () => number;
  /** Called when arranging ends, saved or not. */
  onEnd?: (saved: boolean) => void;
  /** Where the bar with Done sits: at the bottom, unless the page's own parts are there. */
  barAt?: "top" | "bottom";
}

/** Puts a part where `place` says. */
function put(element: HTMLElement, place: Place): void {
  element.classList.add("arrangeable");
  element.style.setProperty("--at-x", `${place.x}px`);
  element.style.setProperty("--at-y", `${place.y}px`);
  element.style.setProperty("--at-size", String(place.size));
}

/** The parts of one page, put where they were kept, and arranged on request. */
export class Arranger {
  private layout: Layout;
  private before: Layout = {};
  private layer: HTMLElement | null = null;
  private frames = new Map<string, HTMLElement>();
  private redraw = 0;
  private readonly unit: () => number;

  constructor(private readonly options: ArrangeOptions) {
    this.unit = options.unit ?? (() => 1);
    this.layout = readLayout(options.storage.getItem(options.key), options.parts.map((part) => part.name));
    for (const part of options.parts) put(part.element, this.place(part.name));
  }

  get arranging(): boolean {
    return this.layer !== null;
  }

  private place(name: string): Place {
    return this.layout[name] ?? HOME;
  }

  private set(name: string, place: Place): void {
    this.layout[name] = place;
    const part = this.options.parts.find((each) => each.name === name);
    if (part) put(part.element, place);
    this.frameAll();
  }

  /** Shows a frame around every part on screen: drag it to move the part,
   *  its corner to resize it. Done keeps the layout, Cancel goes back. */
  start(): void {
    if (this.layer) return;
    this.before = structuredClone(this.layout);
    const layer = document.createElement("div");
    layer.className = "arrange-layer";
    layer.setAttribute("role", "dialog");
    layer.setAttribute("aria-label", "Arrange: drag a part to move it, its corner to resize it");
    for (const part of this.options.parts) {
      const frame = this.frame(part);
      this.frames.set(part.name, frame);
      layer.append(frame);
    }
    layer.append(this.toolbar());
    // Esc cancels and Enter keeps, wherever the focus is; no other key gets
    // past the layer to the page underneath.
    layer.addEventListener("keydown", (event) => {
      event.stopPropagation();
      if (event.key === "Escape") {
        event.preventDefault();
        this.stop(false);
      } else if (event.key === "Enter" && !(event.target instanceof HTMLButtonElement)) {
        event.preventDefault();
        this.stop(true);
      }
    });
    document.body.append(layer);
    document.body.classList.add("arranging");
    this.layer = layer;
    this.frameAll();
    addEventListener("resize", this.onResize);
    this.frames.values().next().value?.focus();
  }

  /** Ends arranging: `save` keeps the layout, otherwise it goes back to how it was. */
  stop(save: boolean): void {
    if (!this.layer) return;
    if (save) {
      this.options.storage.setItem(this.options.key, writeLayout(this.layout));
    } else {
      this.layout = this.before;
      for (const part of this.options.parts) put(part.element, this.place(part.name));
    }
    this.layer.remove();
    this.layer = null;
    this.frames.clear();
    document.body.classList.remove("arranging");
    removeEventListener("resize", this.onResize);
    this.options.onEnd?.(save);
  }

  /** Every part back where the page puts it (still arranging). */
  reset(): void {
    for (const part of this.options.parts) this.set(part.name, { ...HOME });
  }

  private readonly onResize = () => this.frameAll();

  /** Puts every frame over its part, on the next frame. */
  private frameAll(): void {
    cancelAnimationFrame(this.redraw);
    this.redraw = requestAnimationFrame(() => {
      const areas = new Map<string, number>();
      for (const part of this.options.parts) {
        const frame = this.frames.get(part.name);
        if (!frame) continue;
        const box = part.seen ? part.seen() : part.element.getBoundingClientRect();
        const shown =
          box !== null && box.width > 0 && box.height > 0 && getComputedStyle(part.element).visibility !== "hidden";
        frame.hidden = !shown;
        if (!box || !shown) continue;
        areas.set(part.name, box.width * box.height);
        // A small part shows its name only when pointed at or chosen.
        frame.classList.toggle("small", box.width < 140 || box.height < 48);
        Object.assign(frame.style, {
          left: `${box.left}px`,
          top: `${box.top}px`,
          width: `${box.width}px`,
          height: `${box.height}px`,
        });
      }
      for (const [name, z] of stacking(areas)) {
        const frame = this.frames.get(name);
        if (frame) frame.style.zIndex = String(z);
      }
    });
  }

  private frame(part: Part): HTMLElement {
    const frame = document.createElement("div");
    frame.className = "arrange-frame";
    frame.tabIndex = 0;
    frame.setAttribute("role", "button");
    frame.setAttribute("aria-label", `${part.label}: arrows move it, + and - resize it`);
    const label = document.createElement("span");
    label.className = "arrange-label";
    label.textContent = part.label;
    const corner = document.createElement("span");
    corner.className = "arrange-corner";
    corner.setAttribute("aria-hidden", "true");
    frame.append(label, corner);

    frame.addEventListener("pointerdown", (event) => {
      if (event.button !== 0) return;
      event.preventDefault();
      frame.focus();
      frame.setPointerCapture(event.pointerId);
      const start = this.place(part.name);
      const resizing = event.target === corner;
      const box = part.element.getBoundingClientRect();
      const middle = { x: box.left + box.width / 2, y: box.top + box.height / 2 };
      const away = (x: number, y: number) => Math.hypot(x - middle.x, y - middle.y);
      const from = away(event.clientX, event.clientY);
      frame.classList.add("held");
      const move = (next: PointerEvent) => {
        this.set(
          part.name,
          resizing
            ? sizedBy(start, from, away(next.clientX, next.clientY))
            : movedBy(start, next.clientX - event.clientX, next.clientY - event.clientY, this.unit()),
        );
      };
      const end = () => {
        frame.classList.remove("held");
        frame.removeEventListener("pointermove", move);
        frame.removeEventListener("pointerup", end);
        frame.removeEventListener("pointercancel", end);
      };
      frame.addEventListener("pointermove", move);
      frame.addEventListener("pointerup", end);
      frame.addEventListener("pointercancel", end);
    });
    frame.addEventListener("keydown", (event) => {
      const next = nudged(this.place(part.name), event.key, event.shiftKey);
      if (next) {
        event.preventDefault();
        event.stopPropagation();
        this.set(part.name, next);
      }
    });
    // A double click puts the part back where the page puts it.
    frame.addEventListener("dblclick", () => this.set(part.name, { ...HOME }));
    return frame;
  }

  private toolbar(): HTMLElement {
    const bar = document.createElement("div");
    bar.className = `arrange-bar ${this.options.barAt ?? "bottom"}`;
    const said = document.createElement("span");
    said.className = "arrange-said";
    said.textContent = "Drag to move · corner to resize · double-click to put back";
    const button = (text: string, then: () => void, main = false) => {
      const element = document.createElement("button");
      element.type = "button";
      element.textContent = text;
      if (main) element.className = "main";
      element.addEventListener("click", then);
      return element;
    };
    bar.append(
      said,
      button("Reset all", () => this.reset()),
      button("Cancel", () => this.stop(false)),
      button("Done", () => this.stop(true), true),
    );
    return bar;
  }
}
