// Pictures where each arch counts for something: a MiB, a slot or a weight.
import { arch, colours, inMark, line, narrow, random, signs, svg } from "./signs.mjs";

const { ivory, ink, sapin, copper, ember } = colours;

// The mark, drawn with about one arch per MiB of the model file.
const COLUMNS = 27;
const ROWS = 20;
const places = [];
for (let y = ROWS - 1; y >= 0; y--)
  for (let x = 0; x < COLUMNS; x++) if (inMark((x + 0.5) / COLUMNS, (y + 0.5) / ROWS)) places.push([x, y]);

export function loader(share, text) {
  let on = "";
  let off = "";
  places.forEach(([x, y], n) => {
    const path = arch(x * 16, y * 16, 16, signs(text, n >> 3, n & 7));
    if (n < share * places.length) on += path;
    else off += path;
  });
  return svg(COLUMNS * 16, ROWS * 16, line(off, "#6B5F54", 2.2) + line(on, ivory, 5.4));
}

// The 512 slots of the context: what was read, what was written, what is free.
export function context(input, output) {
  const paths = ["", "", ""];
  for (let n = 0; n < 512; n++) {
    const kind = n < input ? 0 : n < input + output ? 1 : 2;
    paths[kind] += arch((n % 64) * 10, Math.floor(n / 64) * 10, 10, kind < 2);
  }
  return svg(640, 80, line(paths[2], "#4E8F7D", 1) + line(paths[0], ivory, 2.8) + line(paths[1], ember, 2.8));
}

// One arch per MiB: the file, then the cache, then what a full context would add.
export function memory(w, tokens) {
  const file = 237;
  const cache = Math.round((tokens * 224) / 1024);
  const columns = narrow(w) ? 20 : 40;
  const size = w / columns;
  const paths = ["", "", ""];
  for (let n = 0; n < file + 448; n++) {
    const kind = n < file ? 0 : n < file + cache ? 1 : 2;
    paths[kind] += arch((n % columns) * size, Math.floor(n / columns) * size, size, kind < 2);
  }
  const drawn = line(paths[2], "#DCCBB9", size * 0.07) + line(paths[0], ink, size * 0.24) + line(paths[1], copper, size * 0.24);
  return svg(w, Math.ceil((file + 448) / columns) * size, drawn);
}

// 28 blocks, and the chosen token going back to the start.
export function loop(w) {
  const small = narrow(w);
  const [height, top, thick] = small ? [250, 150, 11] : [430, 250, 20];
  const step = w / 28;
  const across = small ? 2 : 4;
  const size = (step / across) * 0.86;
  const next = random(9);
  let plain = "";
  let marked = "";
  for (let block = 0; block < 28; block++)
    for (let y = top; y + size < height; y += size * 1.12)
      for (let i = 0; i < across; i++) {
        const path = arch(block * step + i * size, y, size, next() > 0.5);
        if (block % 7 === 6) marked += path;
        else plain += path;
      }
  const bows = [ember, ivory, sapin].map((colour, k) => {
    const inset = k * thick * 1.75 + thick / 2;
    return `<path d="M${inset} ${top - 8}A${w / 2 - inset} ${top - 24 - inset} 0 0 1 ${w - inset} ${top - 8}" stroke="${colour}" stroke-width="${thick}"/>`;
  });
  return svg(w, height, bows.join("") + line(plain, ivory, size * 0.24) + line(marked, ember, size * 0.24));
}
