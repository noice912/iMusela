// The Sound sheet: the speakers it is for, the equaliser's switch, presets,
// 10 or 31 bands on a curve to drag, the five effects, and Also play on.
// Equalizer APO applies the equaliser; the app plays the copies
// (src-tauri/src/sound.rs). Only on the computer: not on a TV, and not on a
// Mac.

import {
  onSoundChanged,
  onSoundOpen,
  onTv,
  soundChange,
  soundState,
  type Sound,
  type SoundChange,
  type SoundEffects,
  type SoundView,
} from "../lib/events";
import {
  alsoRows,
  bandHz,
  dbOf,
  dragBand,
  eqFilters,
  hzLabel,
  hzOf,
  MAX_DB,
  response,
  sameChange,
  THIRD_OCTAVE,
  xOf,
  yOf,
  type AlsoRow,
} from "./sound";

/** The effects, in the order the sheet shows them. */
const EFFECTS: [keyof SoundEffects, string][] = [
  ["bass", "Bass Boost"],
  ["fidelity", "Fidelity"],
  ["ambience", "Ambience"],
  ["surround", "Surround"],
  ["dynamic", "Dynamic Boost"],
];
/** A step of ↑ or ↓ on the curve, and of Page Up or Page Down. */
const STEP_DB = 0.5;
const PAGE_DB = 3;
/** Shift with ← or → moves a band's centre a semitone. */
const SEMITONE = 2 ** (1 / 12);
/** How near a handle a press must be to take it rather than the nearest by frequency. */
const GRAB_PX = 36;
const GRID_DB = [-18, -12, -6, 0, 6, 12, 18];
const GRID_HZ = [50, 100, 200, 500, 1000, 2000, 5000, 10000];
/** Also play on's delay slider: 0 to 500 ms, in steps of 5. */
const MAX_DELAY_MS = 500;
const DELAY_STEP_MS = 5;

export interface SoundSheet {
  open(): void;
  close(): void;
  readonly shown: boolean;
}

/** Sets up the sheet. `beforeOpen` closes whatever else is open over the shelf. */
export function soundSheet(beforeOpen: () => void): SoundSheet {
  const byId = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;
  const sheet = byId("sound");
  const button = byId("sound-button");
  const device = byId<HTMLSelectElement>("sound-device");
  const power = byId<HTMLButtonElement>("sound-on");
  const said = byId("sound-said");
  const importButton = byId<HTMLButtonElement>("sound-import");
  const preset = byId<HTMLSelectElement>("sound-preset");
  const saveButton = byId<HTMLButtonElement>("sound-save");
  const naming = byId("sound-naming");
  const nameField = byId<HTMLInputElement>("sound-name");
  const keep = byId<HTMLButtonElement>("sound-keep");
  const deleteButton = byId<HTMLButtonElement>("sound-delete");
  const ten = byId<HTMLButtonElement>("sound-ten");
  const thirtyOne = byId<HTMLButtonElement>("sound-31");
  const curve = byId<HTMLCanvasElement>("sound-curve");
  const bandSaid = byId("sound-band");
  const effectsBox = byId("sound-effects");
  const alsoPower = byId<HTMLButtonElement>("sound-also-on");
  const alsoSaid = byId("sound-also-said");
  const alsoList = byId("sound-also-list");

  const away = onTv || /Macintosh|Mac OS/.test(navigator.userAgent);
  button.hidden = away;

  let view: SoundView | null = null;
  /** The band chosen on the curve. */
  let chosen = 0;
  /** The band being dragged, and how far from its handle it was taken. */
  let dragging: { index: number; dx: number; dy: number } | null = null;
  /** Said once after something the sheet did, until the next change. */
  let note = "";
  /** Changes not yet made, one asked at a time, in order. */
  const waiting: SoundChange[] = [];
  let asking = false;

  // ---- Asking the app --------------------------------------------------------

  function ask(change: SoundChange) {
    note = "";
    const last = waiting[waiting.length - 1];
    if (last && sameChange(last, change) && change.kind !== "save-preset") waiting[waiting.length - 1] = change;
    else waiting.push(change);
    if (!asking) void next();
  }

  async function next() {
    const change = waiting.shift();
    if (!change) return;
    asking = true;
    try {
      const answer = await soundChange(change);
      if (waiting.length === 0 && !dragging) adopt(answer);
    } catch {
      // The app said no more than that: the next view puts it right.
    } finally {
      asking = false;
      if (waiting.length > 0) void next();
    }
  }

  /** Takes the app's view as the sheet's. */
  function adopt(next: SoundView) {
    view = next;
    draw();
  }

  /** A change made here at once, and asked of the app. */
  function change(local: (sound: Sound) => void, asked: SoundChange) {
    if (view) {
      local(view.sound);
      const equaliser = !["device", "eq-on", "also-on", "also-output"].includes(asked.kind);
      if (equaliser) view.sound.preset = null;
    }
    ask(asked);
    draw();
  }

  // ---- Drawing ----------------------------------------------------------------

  function deviceName(): string {
    const id = view?.sound.device;
    return view?.outputs.find((output) => output.id === id)?.name ?? "these speakers";
  }

  function statusText(): string {
    if (!view) return "";
    if (view.problem) return view.problem;
    if (view.apo === "missing") return "Equalizer APO isn't installed. It's free: equalizerapo.com.";
    if (view.apo === "not-attached") {
      return `Equalizer APO isn't set up for ${deviceName()}. Open its Device Selector and tick them.`;
    }
    if (note) return note;
    if (view.rigcontrol.on) return "RigControl's equaliser is on too, so the two add up. Turn Effects off in RigControl.";
    return view.sound.eq_on ? `On ${deviceName()}` : "The equaliser is off";
  }

  function option(value: string, label: string): HTMLOptionElement {
    const choice = document.createElement("option");
    choice.value = value;
    choice.textContent = label;
    return choice;
  }

  function draw() {
    if (!view || sheet.hidden) return;
    const sound = view.sound;
    said.textContent = statusText();
    importButton.hidden = !view.rigcontrol.importable || view.apo === "missing";

    if (document.activeElement !== device) {
      const outputs = view.outputs.map((output) => option(output.id, output.name));
      if (sound.device && !view.outputs.some((output) => output.id === sound.device)) {
        outputs.unshift(option(sound.device, "Not connected"));
      }
      device.replaceChildren(...outputs);
      device.value = sound.device ?? "";
    }

    power.setAttribute("aria-checked", String(sound.eq_on));
    sheet.classList.toggle("off", !sound.eq_on);

    if (document.activeElement !== preset) {
      const custom = option("", "Custom");
      custom.disabled = true;
      const choices: (HTMLOptionElement | HTMLOptGroupElement)[] = [custom];
      choices.push(...view.presets.map((name) => option(name, name)));
      if (sound.own_presets.length > 0) {
        const yours = document.createElement("optgroup");
        yours.label = "Yours";
        yours.append(...sound.own_presets.map((own) => option(own.name, own.name)));
        choices.push(yours);
      }
      preset.replaceChildren(...choices);
      preset.value = sound.preset ?? "";
    }
    const own = sound.own_presets.some((own) => own.name === sound.preset);
    deleteButton.disabled = !own;
    deleteButton.title = own ? `Delete ${sound.preset}` : "Only your own presets can be deleted";

    ten.setAttribute("aria-checked", String(sound.mode === "ten"));
    thirtyOne.setAttribute("aria-checked", String(sound.mode === "thirty-one"));

    for (const [name] of EFFECTS) {
      const slider = effectsBox.querySelector<HTMLInputElement>(`input[data-effect="${name}"]`);
      const value = effectsBox.querySelector<HTMLElement>(`[data-value="${name}"]`);
      if (slider && document.activeElement !== slider) slider.value = String(sound.effects[name]);
      if (value) value.textContent = String(sound.effects[name]);
    }
    drawCurve();
    drawAlso();
  }

  // ---- Also play on -------------------------------------------------------------

  interface AlsoLine {
    row: HTMLElement;
    tick: HTMLInputElement;
    name: HTMLElement;
    said: HTMLElement;
    sliders: HTMLElement[];
    delay: HTMLInputElement;
    delayValue: HTMLElement;
    volume: HTMLInputElement;
    volumeValue: HTMLElement;
  }
  const alsoLines = new Map<string, AlsoLine>();

  /** An output kept for Also play on, added the first time it is touched. */
  function kept(sound: Sound, id: string, name: string) {
    let found = sound.also_outputs.find((output) => output.id.toLowerCase() === id.toLowerCase());
    if (!found) {
      found = { id, name, ticked: true, delay_ms: 0, volume: 100 };
      sound.also_outputs.push(found);
    }
    return found;
  }

  function slider(label: string, max: number, step: number): { box: HTMLElement; input: HTMLInputElement; value: HTMLElement } {
    const box = document.createElement("label");
    box.className = "sound-also-slider";
    const words = document.createElement("span");
    words.textContent = label;
    const input = document.createElement("input");
    input.type = "range";
    input.min = "0";
    input.max = String(max);
    input.step = String(step);
    const value = document.createElement("span");
    value.className = "sound-value";
    box.append(words, input, value);
    return { box, input, value };
  }

  function alsoLine(id: string): AlsoLine {
    const row = document.createElement("div");
    row.className = "sound-also-row";
    const tickBox = document.createElement("label");
    tickBox.className = "sound-also-tick";
    const tick = document.createElement("input");
    tick.type = "checkbox";
    const name = document.createElement("span");
    name.className = "sound-also-name";
    tickBox.append(tick, name);
    const said = document.createElement("span");
    said.className = "sound-also-state";
    const delay = slider("Delay", MAX_DELAY_MS, DELAY_STEP_MS);
    const volume = slider("Volume", 100, 1);
    row.append(tickBox, said, delay.box, volume.box);
    const line: AlsoLine = {
      row,
      tick,
      name,
      said,
      sliders: [delay.box, volume.box],
      delay: delay.input,
      delayValue: delay.value,
      volume: volume.input,
      volumeValue: volume.value,
    };
    const nameOf = () => name.textContent ?? "";
    tick.addEventListener("change", () => {
      const ticked = tick.checked;
      change((sound) => (kept(sound, id, nameOf()).ticked = ticked), { kind: "also-output", id, name: nameOf(), ticked });
    });
    delay.input.addEventListener("input", () => {
      const delay_ms = Number(line.delay.value);
      change((sound) => (kept(sound, id, nameOf()).delay_ms = delay_ms), { kind: "also-output", id, delay_ms });
    });
    volume.input.addEventListener("input", () => {
      const level = Number(line.volume.value);
      change((sound) => (kept(sound, id, nameOf()).volume = level), { kind: "also-output", id, volume: level });
    });
    return line;
  }

  function fill(line: AlsoLine, row: AlsoRow) {
    line.row.classList.toggle("ticked", row.ticked);
    line.row.classList.toggle("playing", row.said === "Playing");
    line.tick.checked = row.ticked;
    line.name.textContent = row.name;
    line.said.textContent = row.said;
    for (const box of line.sliders) box.hidden = !row.ticked;
    if (document.activeElement !== line.delay) line.delay.value = String(row.delay_ms);
    if (document.activeElement !== line.volume) line.volume.value = String(row.volume);
    line.delayValue.textContent = `${row.delay_ms} ms`;
    line.volumeValue.textContent = `${row.volume}%`;
    line.delay.setAttribute("aria-label", `Delay for ${row.name}`);
    line.volume.setAttribute("aria-label", `Volume for ${row.name}`);
  }

  function drawAlso() {
    if (!view) return;
    const sound = view.sound;
    alsoPower.setAttribute("aria-checked", String(sound.also_on));
    alsoList.classList.toggle("off", !sound.also_on);
    const rows = alsoRows(view);
    const why = [view.also.why_not, ...view.also.notes].filter((line): line is string => Boolean(line));
    if (!sound.also_on) alsoSaid.textContent = `A copy of ${deviceName()} on the outputs ticked below`;
    else if (rows.length === 0) alsoSaid.textContent = "There's no other output to play on.";
    else alsoSaid.textContent = why.join(" ");

    const ids = rows.map((row) => row.id);
    for (const [id, line] of alsoLines) {
      if (!ids.includes(id)) {
        line.row.remove();
        alsoLines.delete(id);
      }
    }
    const lines = rows.map((row) => {
      let line = alsoLines.get(row.id);
      if (!line) {
        line = alsoLine(row.id);
        alsoLines.set(row.id, line);
      }
      fill(line, row);
      return line.row;
    });
    // Moved only when the order changed, so a slider being dragged keeps its place.
    const shown = Array.from(alsoList.children);
    if (shown.length !== lines.length || lines.some((row, at) => shown[at] !== row)) alsoList.replaceChildren(...lines);
  }

  /** The bands as the curve shows them: centre and gain. */
  function bands(): { hz: number; db: number }[] {
    if (!view) return [];
    const sound = view.sound;
    return sound.mode === "ten" ? sound.bands : THIRD_OCTAVE.map((hz, at) => ({ hz, db: sound.third_octave[at] ?? 0 }));
  }

  function drawCurve() {
    if (!view) return;
    const ratio = devicePixelRatio || 1;
    const width = curve.clientWidth;
    const height = curve.clientHeight;
    if (width === 0 || height === 0) return;
    if (curve.width !== Math.round(width * ratio) || curve.height !== Math.round(height * ratio)) {
      curve.width = Math.round(width * ratio);
      curve.height = Math.round(height * ratio);
    }
    const pen = curve.getContext("2d");
    if (!pen) return;
    pen.setTransform(ratio, 0, 0, ratio, 0, 0);
    pen.clearRect(0, 0, width, height);
    const colour = getComputedStyle(curve).color;
    const font = getComputedStyle(curve).fontFamily;

    // The grid: every 6 dB, and the round frequencies, labelled.
    pen.lineWidth = 1;
    pen.font = `600 12px ${font}`;
    for (const db of GRID_DB) {
      pen.strokeStyle = db === 0 ? "rgba(255,255,255,0.32)" : "rgba(255,255,255,0.08)";
      pen.beginPath();
      pen.moveTo(0, Math.round(yOf(db, height)) + 0.5);
      pen.lineTo(width, Math.round(yOf(db, height)) + 0.5);
      pen.stroke();
      if (db !== 0) {
        pen.fillStyle = "rgba(255,255,255,0.4)";
        pen.fillText(`${db > 0 ? "+" : ""}${db}`, 6, yOf(db, height) - 4);
      }
    }
    for (const hz of GRID_HZ) {
      const x = Math.round(xOf(hz, width)) + 0.5;
      pen.strokeStyle = "rgba(255,255,255,0.08)";
      pen.beginPath();
      pen.moveTo(x, 0);
      pen.lineTo(x, height);
      pen.stroke();
      pen.fillStyle = "rgba(255,255,255,0.4)";
      pen.fillText(hzLabel(hz), x + 4, height - 6);
    }

    // The curve, filled to the 0 dB line; faint while the equaliser is off.
    const sound = view.sound;
    const filters = [...eqFilters(sound.mode, sound.bands, sound.third_octave), ...view.fx.effects];
    const zero = yOf(0, height);
    const line = new Path2D();
    for (let x = 0; x <= width; x += 2) {
      const y = yOf(Math.max(-MAX_DB, Math.min(MAX_DB, response(filters, 0, hzOf(x, width)))), height);
      if (x === 0) line.moveTo(x, y);
      else line.lineTo(x, y);
    }
    const area = new Path2D(line);
    area.lineTo(width, zero);
    area.lineTo(0, zero);
    area.closePath();
    const glow = pen.createLinearGradient(0, 0, 0, height);
    glow.addColorStop(0, colour);
    glow.addColorStop(0.5, "transparent");
    glow.addColorStop(1, colour);
    const strength = sound.eq_on ? 1 : 0.35;
    pen.globalAlpha = strength * 0.22;
    pen.fillStyle = glow;
    pen.fill(area);
    pen.globalAlpha = strength;
    pen.strokeStyle = colour;
    pen.lineWidth = 2.5;
    pen.shadowColor = colour;
    pen.shadowBlur = 12;
    pen.stroke(line);
    pen.shadowBlur = 0;

    // The handles: one per band, the chosen one ringed.
    const all = bands();
    const big = sound.mode === "ten";
    all.forEach((band, index) => {
      const x = xOf(band.hz, width);
      const y = yOf(band.db, height);
      pen.beginPath();
      pen.arc(x, y, big ? 7 : 4, 0, Math.PI * 2);
      pen.fillStyle = index === chosen ? colour : "rgba(255,255,255,0.85)";
      pen.fill();
      if (index === chosen) {
        pen.beginPath();
        pen.arc(x, y, big ? 12 : 8, 0, Math.PI * 2);
        pen.strokeStyle = colour;
        pen.lineWidth = 2;
        pen.stroke();
      }
    });
    pen.globalAlpha = 1;

    const band = all[chosen];
    if (band) {
      const text = `${bandHz(band.hz)}  ${band.db > 0 ? "+" : ""}${band.db.toFixed(1)} dB`;
      bandSaid.textContent = text;
      curve.setAttribute("aria-valuenow", String(band.db));
      curve.setAttribute("aria-valuetext", text);
    }
  }

  // ---- Changing the bands -------------------------------------------------------

  /** Sets band `index` to `next` (its centre too in 10-band mode). */
  function setBand(index: number, next: { hz: number; db: number }) {
    if (!view) return;
    if (view.sound.mode === "ten") {
      const moved = next.hz !== view.sound.bands[index].hz;
      change(
        (sound) => (sound.bands = sound.bands.map((band, at) => (at === index ? next : band))),
        moved ? { kind: "band", index, hz: next.hz, db: next.db } : { kind: "band", index, db: next.db },
      );
    } else {
      change((sound) => (sound.third_octave[index] = next.db), { kind: "third-octave", index, db: next.db });
    }
  }

  function point(event: PointerEvent): { x: number; y: number } {
    const box = curve.getBoundingClientRect();
    return { x: event.clientX - box.left, y: event.clientY - box.top };
  }

  curve.addEventListener("pointerdown", (event) => {
    if (!view || event.button !== 0) return;
    const { x, y } = point(event);
    const width = curve.clientWidth;
    const height = curve.clientHeight;
    const all = bands();
    const places = all.map((band) => ({ x: xOf(band.hz, width), y: yOf(band.db, height) }));
    const near = (a: { x: number }, b: { x: number }) => Math.abs(a.x - x) - Math.abs(b.x - x);
    let index = places.map((_, at) => at).sort((a, b) => near(places[a], places[b]))[0];
    if (view.sound.mode === "ten") {
      const distance = (at: number) => Math.hypot(places[at].x - x, places[at].y - y);
      const closest = places.map((_, at) => at).sort((a, b) => distance(a) - distance(b))[0];
      if (distance(closest) <= GRAB_PX) index = closest;
    }
    chosen = index;
    // Taken by its handle, it stays under the pointer as it was taken; in
    // 31-band mode the band jumps to the pointer's height.
    const taken = view.sound.mode === "ten" && Math.hypot(places[index].x - x, places[index].y - y) <= GRAB_PX;
    dragging = { index, dx: taken ? places[index].x - x : 0, dy: taken ? places[index].y - y : 0 };
    curve.setPointerCapture(event.pointerId);
    curve.focus();
    if (!taken) move(event);
    else draw();
  });

  function move(event: PointerEvent) {
    if (!view || !dragging) return;
    const { x, y } = point(event);
    const size = { width: curve.clientWidth, height: curve.clientHeight };
    const at = { x: x + dragging.dx, y: y + dragging.dy };
    if (view.sound.mode === "ten") {
      setBand(dragging.index, dragBand(view.sound.bands, dragging.index, at.x, at.y, size)[dragging.index]);
    } else {
      const db = Math.round(Math.max(-MAX_DB, Math.min(MAX_DB, dbOf(at.y, size.height))) * 10) / 10;
      setBand(dragging.index, { hz: THIRD_OCTAVE[dragging.index], db });
    }
  }

  curve.addEventListener("pointermove", move);
  const letGo = () => {
    if (!dragging) return;
    dragging = null;
    // The app's answer, once every change is made.
    if (waiting.length === 0 && !asking) void soundState().then(adopt);
  };
  curve.addEventListener("pointerup", letGo);
  curve.addEventListener("pointercancel", letGo);
  // A double click puts the band back at 0 dB.
  curve.addEventListener("dblclick", () => {
    const band = bands()[chosen];
    if (band) setBand(chosen, { hz: band.hz, db: 0 });
  });

  curve.addEventListener("keydown", (event) => {
    if (!view) return;
    const all = bands();
    const band = all[chosen];
    if (!band) return;
    const gain = (by: number) => Math.round(Math.max(-MAX_DB, Math.min(MAX_DB, band.db + by)) * 10) / 10;
    let handled = true;
    if ((event.key === "ArrowLeft" || event.key === "ArrowRight") && event.shiftKey && view.sound.mode === "ten") {
      const width = curve.clientWidth;
      const hz = band.hz * (event.key === "ArrowRight" ? SEMITONE : 1 / SEMITONE);
      const moved = dragBand(view.sound.bands, chosen, xOf(hz, width), yOf(band.db, 100), { width, height: 100 });
      setBand(chosen, { hz: moved[chosen].hz, db: band.db });
    } else if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
      chosen = Math.max(0, Math.min(all.length - 1, chosen + (event.key === "ArrowRight" ? 1 : -1)));
      draw();
    } else if (event.key === "ArrowUp" || event.key === "ArrowDown") {
      setBand(chosen, { hz: band.hz, db: gain(event.key === "ArrowUp" ? STEP_DB : -STEP_DB) });
    } else if (event.key === "Home") {
      setBand(chosen, { hz: band.hz, db: 0 });
    } else if (event.key === "PageUp" || event.key === "PageDown") {
      setBand(chosen, { hz: band.hz, db: gain(event.key === "PageUp" ? PAGE_DB : -PAGE_DB) });
    } else {
      handled = false;
    }
    if (handled) event.preventDefault();
  });

  // ---- The rest of the sheet ----------------------------------------------------

  for (const [name, label] of EFFECTS) {
    const row = document.createElement("label");
    row.className = "sound-effect";
    const words = document.createElement("span");
    words.textContent = label;
    const slider = document.createElement("input");
    slider.type = "range";
    slider.min = "0";
    slider.max = "100";
    slider.step = "1";
    slider.dataset.effect = name;
    const value = document.createElement("span");
    value.className = "sound-value";
    value.dataset.value = name;
    slider.addEventListener("input", () => {
      const level = Number(slider.value);
      change((sound) => (sound.effects[name] = level), { kind: "effect", name, level });
    });
    row.append(words, slider, value);
    effectsBox.append(row);
  }

  device.addEventListener("change", () => change((sound) => (sound.device = device.value), { kind: "device", id: device.value }));
  power.addEventListener("click", () => {
    const on = !(view?.sound.eq_on ?? false);
    change((sound) => (sound.eq_on = on), { kind: "eq-on", on });
  });
  alsoPower.addEventListener("click", () => {
    const on = !(view?.sound.also_on ?? false);
    change((sound) => (sound.also_on = on), { kind: "also-on", on });
  });
  ten.addEventListener("click", () => {
    chosen = 0;
    change((sound) => (sound.mode = "ten"), { kind: "mode", mode: "ten" });
  });
  thirtyOne.addEventListener("click", () => {
    chosen = 0;
    change((sound) => (sound.mode = "thirty-one"), { kind: "mode", mode: "thirty-one" });
  });
  preset.addEventListener("change", () => {
    if (preset.value) ask({ kind: "preset", name: preset.value });
    preset.blur();
  });
  importButton.addEventListener("click", () => {
    ask({ kind: "import-rig-control" });
    note = "Started from RigControl's equaliser. Its effects can't be read back, so they stay as they were.";
  });

  function showNaming(on: boolean) {
    naming.hidden = !on;
    saveButton.hidden = on;
    if (on) {
      nameField.value = view?.sound.preset && view.sound.own_presets.some((own) => own.name === view?.sound.preset) ? view.sound.preset : "";
      nameField.focus();
      // Typing replaces the name offered.
      nameField.select();
    } else {
      saveButton.focus();
    }
  }
  saveButton.addEventListener("click", () => showNaming(true));
  const keepName = () => {
    ask({ kind: "save-preset", name: nameField.value });
    showNaming(false);
  };
  keep.addEventListener("click", keepName);
  nameField.addEventListener("keydown", (event) => {
    if (event.key === "Enter") keepName();
    else if (event.key === "Escape") showNaming(false);
    else return;
    event.preventDefault();
    event.stopPropagation();
  });
  deleteButton.addEventListener("click", () => {
    if (view?.sound.preset) ask({ kind: "delete-preset", name: view.sound.preset });
  });

  // ---- Opening and closing ----------------------------------------------------

  function open() {
    if (away || !sheet.hidden) return;
    beforeOpen();
    sheet.hidden = false;
    button.classList.add("on");
    button.setAttribute("aria-expanded", "true");
    naming.hidden = true;
    saveButton.hidden = false;
    void soundState().then((next) => {
      adopt(next);
    });
    draw();
    power.focus();
  }

  function close() {
    if (sheet.hidden) return;
    const inside = sheet.contains(document.activeElement);
    sheet.hidden = true;
    dragging = null;
    button.classList.remove("on");
    button.setAttribute("aria-expanded", "false");
    if (inside) button.focus();
  }

  if (!away) {
    button.addEventListener("click", () => (sheet.hidden ? open() : close()));
    byId("sound-close").addEventListener("click", close);
    // A press anywhere else closes it.
    addEventListener("pointerdown", (event) => {
      const target = event.target as Node;
      if (!sheet.hidden && !sheet.contains(target) && !button.contains(target)) close();
    });
    // The page's own keys stay out of the sheet; Esc closes it.
    sheet.addEventListener("keydown", (event) => {
      if (event.key === "Escape") {
        event.preventDefault();
        close();
      }
      event.stopPropagation();
    });
    void onSoundChanged((next) => {
      if (waiting.length === 0 && !asking && !dragging) adopt(next);
    });
    void onSoundOpen(open);
    new ResizeObserver(() => drawCurve()).observe(curve);
  }

  return {
    open,
    close,
    get shown() {
      return !sheet.hidden;
    },
  };
}
