// The wall behind the console: the README in signs, in blocks of sixteen bytes.
// Away from the mark, most blocks are woven four times at half the size. Where
// a sign falls inside the mark it takes its light, so the mark is never a layer.
import { CELL, bow, shape, svg } from "./signs.mjs";

const COLUMNS = 16;
const ROWS = 8;
const [WIDTH, HEIGHT] = [COLUMNS * CELL, ROWS * CELL];
// The mark lights by parts of four columns.
const PART = 4;
const HALF = 0.5;
const WHOLE = 0.25;
// Colours of a block, each from a draw between 0 and 1.
const LARGE = [["warm", 0.8], ["cool", 0.55], ["quiet", 0]];
const FINE = [["warm", 0.74], ["cool", 0.5], ["bright", 0.42], ["pale", 0]];
// The same draws at each visit.
const LCG = { seed: 777, by: 48271, of: 2147483647 };

// `width` and `height` are in units of a sign, CELL wide. `inside` tells where
// the mark is, and `centre` where its arches stand.
export function draw(data, { width, height, centre, inside }) {
  let [seed, n] = [LCG.seed, 0];
  const next = () => (seed = (seed * LCG.by) % LCG.of) / LCG.of;
  const block = (x, y, scale, colours) => {
    let rest = "";
    const parts = Array(COLUMNS / PART).fill("");
    let hit = false;
    for (let column = 0; column < COLUMNS; column++) {
      const byte = data[(n * COLUMNS + column) % data.length];
      for (let row = 0; row < ROWS; row++) {
        const sign = bow(column * CELL, row * CELL, Boolean((byte >> row) & 1));
        if (inside(x + (column + HALF) * CELL * scale, y + (row + HALF) * CELL * scale)) {
          parts[Math.floor(column / PART)] += sign;
          hit = true;
        } else rest += sign;
      }
    }
    const paint = () => {
      const chance = next();
      const [colour] = colours.find(([, from]) => chance >= from);
      const mark = parts.map((d, k) => {
        const [across, up] = [centre[0] - x - (k + HALF) * PART * CELL * scale, centre[1] - y - HALF * HEIGHT * scale];
        // From 0 on its left foot to 1 on its right one.
        const turn = Math.atan2(Math.max(0, up), across) / Math.PI;
        return d && `<path class="trace" data-turn="${turn.toFixed(3)}" d="${d}"/>`;
      });
      n++;
      return `<g class="block" transform="translate(${x} ${y}) scale(${scale})">${shape(colour, rest)}${mark.join("")}</g>`;
    };
    return { hit, paint };
  };
  let art = "";
  for (let y = 0; y < height; y += HEIGHT) {
    for (let x = 0; x < width; x += WIDTH) {
      const large = block(x, y, 1, LARGE);
      if (large.hit || next() < WHOLE) {
        art += large.paint();
        continue;
      }
      let four = "";
      for (const down of [0, HALF])
        for (const over of [0, HALF]) four += block(x + over * WIDTH, y + down * HEIGHT, HALF, FINE).paint();
      art += `<g class="fine">${four}</g>`;
    }
  }
  return svg(width / CELL, height / CELL, art);
}

// The wall on screen. tokens/layout.css places the halo, an empty box that holds
// the mark, so the drawing follows the layout and knows no dimension of it.
export class Wall {
  constructor(root, halo, outline, data) {
    Object.assign(this, { root, halo, data, share: 1, parts: [] });
    this.view = outline.ownerSVGElement.viewBox.baseVal;
    this.outline = new Path2D(outline.getAttribute("d"));
    // It only says what is inside the mark. Held by the processor: one of the graphics card is lost
    // when the card's process starts again, and then finds nothing inside.
    this.context = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
    new ResizeObserver(() => this.fit()).observe(root);
    this.fit();
  }

  fit() {
    const [ground, mark] = [this.root, this.halo].map((node) => node.getBoundingClientRect());
    if (!ground.width || !ground.height) return;
    const [left, top] = [mark.left - ground.left, mark.top - ground.top];
    const size = [ground.width, ground.height, left, top, mark.width].map(Math.round).join(" ");
    if (size === this.size) return;
    this.size = size;
    const unit = parseFloat(getComputedStyle(this.root).getPropertyValue("--cell")) / CELL;
    const scale = this.view.width / mark.width;
    this.root.innerHTML = draw(this.data, {
      width: ground.width / unit,
      height: ground.height / unit,
      centre: [(left + mark.width / 2) / unit, (top + mark.height) / unit],
      inside: (x, y) => this.context.isPointInPath(this.outline, (x * unit - left) * scale, (y * unit - top) * scale, "evenodd"),
    });
    this.parts = [...this.root.querySelectorAll(".trace")].sort((a, b) => a.dataset.turn - b.dataset.turn);
    this.light(this.share);
  }

  // The mark lights from its left foot to its right one, by a share of its parts.
  light(share) {
    this.share = share;
    this.parts.forEach((part, n) => part.classList.toggle("on", n < Math.round(share * this.parts.length)));
  }
}
