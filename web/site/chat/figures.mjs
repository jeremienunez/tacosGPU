// The figures of an answer, updated while it is written: a line under it, the
// context under the message box, and three of them as rings. In the dome, the
// model on its way.
import { figures } from "./dialogue.mjs";
import { MIB, names } from "../machine.mjs";
import { size } from "../models.mjs";

const get = (id) => document.getElementById(id);
const DASH = "–";
const SECOND = 1000;
// Under ten, a speed needs a second decimal.
const TEN = 10;
// End of the speed ring, in tokens per second.
export const SCALE = 128;
// The speed ring moves every so many tokens, so it never pulls the eye off a line.
const BEAT = 12;

export const count = (value, digits = 0) =>
  value === null || !Number.isFinite(value) ? DASH
    : value.toLocaleString("en", { minimumFractionDigits: digits, maximumFractionDigits: digits });
export const time = (ms) =>
  ms === null ? DASH : ms < SECOND ? `${count(ms)} ms` : `${count(ms / SECOND, 2)} s`;
const rate = (value, digits) => count(value, value !== null && value < TEN ? 2 : digits);

// Memory in words and as a share. A graphics card has a whole to fill: what the whole
// context would take. On the processor the figure is ordinary memory and its ring stays empty.
export function memory({ bytes: held, whole }) {
  const mib = count(held / MIB);
  return whole ? { value: `${mib} / ${count(whole / MIB)}`, name: "MiB VRAM", share: held / whole }
    : { value: mib, name: "MiB RAM, estimated", share: null };
}

export class Figures {
  constructor({ rings, loader, wall }) {
    Object.assign(this, { rings, loader, wall, shown: "", held: null, room: null, context: null, used: 0, grown: {} });
    this.clear();
  }

  // One line of figures, under the answer that is being written.
  attach(turn) {
    turn.after.append(get("figures"));
    this.show({ offsets: [] });
  }

  clear() {
    get("console").append(get("figures"));
    this.rest();
  }

  // No model on its way.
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
    this.grow("got", share);
  }

  // The size of a figure says its share, from 0 to 1. Only a change is written.
  grow(id, share) {
    if (this.grown[id] === share) return;
    this.grown[id] = share;
    get(id).style.setProperty("--share", share);
  }

  progress(share, mib, model, piece) {
    this.load("load", share, piece);
    get("got").textContent = count(mib);
    get("unit").textContent = `of ${size(model.bytes)} from Hugging Face, once`;
    this.rings.set([0, 0, 0]);
  }

  // The engine reads the whole file for its hash and says nothing of how far it is.
  check(file) {
    this.load("check");
    get("got").textContent = size(file.size);
    get("unit").textContent = "being checked on this device";
    this.rings.set([0, 0, 0]);
  }

  show(run) {
    const { first, speed, reading, used } = figures(run);
    // Until the engine has counted the question, the window holds what it held.
    if (run.input) this.used = used;
    const written = run.offsets.length;
    if (speed === null || this.held === null || written % BEAT === 0 || run.done) this.held = speed;
    get("speed").textContent = rate(speed, 1);
    this.grow("speed", Math.min(1, (this.held ?? 0) / SCALE));
    get("used").textContent = this.room ? `${count(this.used)} of ${count(this.context)} tokens` : "";
    get("figures").hidden = !written;
    get("first").textContent = time(first);
    get("reading").textContent = rate(reading, 0);
    if (written || run.done) this.load("idle");
    this.rings.set([(this.held ?? 0) / SCALE, this.context ? this.used / this.context : 0, this.room?.share ?? null]);
  }

  // What the engine reports once it is open: the path, the memory, the start.
  engine(engine) {
    this.room = memory(engine.memory());
    this.context = engine.can.context;
    get("reserved").textContent = this.room.value;
    get("reserved-name").textContent = this.room.name;
    this.holds(engine);
    const { backend, fallback } = engine.model ?? {};
    if (!backend) return;
    get("backend").textContent = [names[backend], fallback && `WebGPU refused: ${fallback}`,
      `ready in ${time(engine.loadMs)}`].filter(Boolean).join(", ");
  }

  // A processor may hold less than the file allows: the page says both. Without an engine, or
  // with the whole context, there is nothing to say.
  holds(engine) {
    const [held, allowed] = [engine?.can.context, engine?.record.context];
    get("holds").textContent = held < allowed ? `Holds ${count(held)} tokens here, of the ${count(allowed)} of its file.` : "";
  }
}
