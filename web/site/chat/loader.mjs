// The loader. 128 signs, as many as the weights of a block, in a half disc of
// eight rings: 2, 6, 10 and up to 30, so each sign has the same room and stands
// for the same share of the file. They light from the middle, and each takes a bit
// of the bytes that brought it. Once the engine is ready they fold into the mark.
import { CELL, bytes } from "../pictures/signs.mjs";

const RINGS = 8;
export const SIGNS = 128;
// Ring k holds 4k + 2 signs of one CELL along half a circle.
const STEP = (4 * CELL) / Math.PI;
const CORE = CELL / 2;
const REACH = RINGS * STEP + CORE;
const TURN = 180;
const MARGIN = 4;
// The three arches of the mark, as shares of the reach.
export const ARCHES = [0.36, 0.62, 0.88];
// A file that is already here shows the four bytes it starts with.
const MAGIC = bytes("GGUF");

// Places from the centre of the arch, `y` up, in the order they light.
export function places() {
  return Array.from({ length: RINGS }, (_, ring) => {
    const count = 4 * ring + 2;
    const r = CORE + (ring + 0.5) * STEP;
    return Array.from({ length: count }, (_, i) => {
      const angle = (Math.PI * (i + 0.5)) / count;
      return { ring, angle, x: -r * Math.cos(angle), y: r * Math.sin(angle) };
    });
  }).flat();
}

export const lit = (share) => Math.floor(share * SIGNS);
export const up = (piece, n) => Boolean((piece[(n >> 3) % piece.length] >> (n & 7)) & 1);

export class Loader {
  constructor(root, sheet) {
    Object.assign(this, { sheet, shown: 0 });
    const short = (value) => Number(value.toFixed(2));
    const signs = places().map(({ angle, x, y }) =>
      `<g transform="translate(${short(REACH + x)} ${short(REACH - y)}) rotate(${short((angle * TURN) / Math.PI - TURN / 2)})">` +
      '<path class="sign" d="M-4.8 5.4V-.6a4.8 4.8 0 0 1 9.6 0V5.4"/></g>');
    const arches = ARCHES.map((share) => {
      const r = short(REACH * share);
      return `<path class="band" pathLength="100" d="M${short(REACH - r)} ${short(REACH)}a${r} ${r} 0 0 1 ${2 * r} 0"/>`;
    });
    const [width, height] = [2 * REACH + 2 * MARGIN, REACH + 2 * MARGIN].map(short);
    root.innerHTML = `<svg viewBox="${-MARGIN} ${-MARGIN} ${width} ${height}">${signs.join("")}${arches.join("")}</svg>`;
    this.signs = [...root.querySelectorAll(".sign")];
    // The content policy refuses style attributes in markup: delays are set here.
    places().forEach(({ ring }, n) => this.signs[n].style.setProperty("--ring", ring));
    root.querySelectorAll(".band").forEach((band, ring) => band.style.setProperty("--ring", ring));
  }

  // idle, load by a share of the file, check while the engine reads it, done.
  set(state, share = state === "idle" ? 0 : 1, piece = MAGIC) {
    this.sheet.dataset.load = state;
    const count = lit(share);
    for (let n = Math.min(count, this.shown); n < Math.max(count, this.shown); n++) {
      this.signs[n].classList.toggle("on", n < count);
      this.signs[n].classList.toggle("down", !up(piece, n));
    }
    this.shown = count;
  }
}
