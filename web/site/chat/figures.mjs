// The figures of an answer, updated while it is written: the speed in the dome,
// the rest in the margin on the line of the answer, three of them as rings.
import { CONTEXT, figures } from "./dialogue.mjs";
import { MIB, names } from "../machine.mjs";
import { size } from "../models.mjs";
import { bytes, weave } from "../pictures/signs.mjs";

const get = (id) => document.getElementById(id);
const DASH = "–";
const SECOND = 1000;
// Under ten, a speed needs a second decimal.
const TEN = 10;
// End of the speed ring, in tokens per second.
export const SCALE = 128;
// The speed ring moves every so many tokens, so it never pulls the eye off a line.
const BEAT = 12;
// The ribbon: 16 signs across, two bytes per row, seven rows at most.
const RIBBON = { columns: 16, bytes: 2, rows: 7 };

export const count = (value, digits = 0) =>
  value === null || !Number.isFinite(value) ? DASH
    : value.toLocaleString("en", { minimumFractionDigits: digits, maximumFractionDigits: digits });
export const time = (ms) =>
  ms === null ? DASH : ms < SECOND ? `${count(ms)} ms` : `${count(ms / SECOND, 2)} s`;
const rate = (value, digits) => count(value, value !== null && value < TEN ? 2 : digits);

// Memory in words and as a share. Only a graphics card has a budget to fill:
// on the CPU path the figure is ordinary memory and its ring stays empty.
export function memory({ bytes: held, budget }) {
  const mib = count(held / MIB);
  return budget ? { value: `${mib} / ${count(budget / MIB)}`, name: "MiB VRAM", share: held / budget }
    : { value: mib, name: "MiB RAM, estimated", share: null };
}

// The last bytes written, and the newest row apart: it turns over as it lands.
export function ribbon(text) {
  const data = bytes(text);
  if (!data.length) return "";
  const rows = Math.ceil(data.length / RIBBON.bytes);
  const from = Math.max(0, rows - RIBBON.rows) * RIBBON.bytes;
  const last = (rows - 1) * RIBBON.bytes;
  const draw = (count, start) => weave(data, { columns: RIBBON.columns, rows: count, down: true, from: start });
  const older = (last - from) / RIBBON.bytes;
  return (older ? `<div>${draw(older, from)}</div>` : "") + `<div class="fresh">${draw(1, last)}</div>`;
}

export class Figures {
  constructor({ rings, loader, wall }) {
    Object.assign(this, { rings, loader, wall, shown: "", held: null, room: null });
    this.clear();
  }

  // Give the margin to a new answer. The answer before keeps its speed alone.
  attach(turn) {
    const before = get("figures").closest(".turn");
    if (before) {
      const line = document.createElement("p");
      line.className = "marg rate night";
      line.textContent = `${get("speed").textContent} tok/s`;
      before.append(line);
    }
    turn.append(get("figures"));
    get("figures").hidden = false;
    this.show({ offsets: [] });
  }

  clear() {
    get("console").append(get("figures"));
    get("figures").hidden = true;
    this.rest();
  }

  // No model on its way: the dome goes back to the speed.
  rest() {
    this.load("idle");
    this.show({ offsets: [] });
  }

  // The loader and the mark on the wall show the same share.
  load(state, share = 1, piece = undefined) {
    if (`${state} ${share}` === this.shown) return;
    this.shown = `${state} ${share}`;
    this.loader.set(state, state === "idle" ? 0 : share, piece);
    this.wall.light(share);
  }

  progress(share, mib, model, piece) {
    this.load("load", share, piece);
    get("speed").textContent = count(mib);
    get("unit").textContent = `of ${size(model.bytes)}`;
    this.rings.set([0, 0, 0]);
  }

  // The engine reads the whole file for its hash and says nothing of how far it is.
  check(file) {
    this.load("check");
    get("speed").textContent = size(file.size);
    get("unit").textContent = "on this device";
    this.rings.set([0, 0, 0]);
  }

  show(run, text = "") {
    const { first, speed, reading, used } = figures(run);
    const written = run.offsets.length;
    if (speed === null || this.held === null || written % BEAT === 0 || run.done) this.held = speed;
    get("speed").textContent = rate(speed, 1);
    get("unit").textContent = `tok/s decode, scale ${SCALE}`;
    get("used").textContent = `${count(used)} / ${CONTEXT}`;
    get("first").textContent = time(first);
    get("reading").textContent = rate(reading, 0);
    get("ribbon").innerHTML = ribbon(text);
    if (written || run.done) this.load("idle");
    this.rings.set([(this.held ?? 0) / SCALE, used / CONTEXT, this.room?.share ?? null]);
  }

  // What the engine reports once it is open: the path, the memory, the start.
  engine(engine) {
    this.room = memory(engine.memory());
    get("reserved").textContent = this.room.value;
    get("reserved-name").textContent = this.room.name;
    const { backend, fallback } = engine.model ?? {};
    if (!backend) return;
    get("backend").textContent = [names[backend], fallback && `WebGPU refused: ${fallback}`,
      `ready in ${time(engine.loadMs)}`].filter(Boolean).join(", ");
  }
}
