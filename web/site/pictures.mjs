// The pictures of the page. Each takes a width in CSS pixels and gives an SVG.
import { arch, colours, inMark, line, random, signs, svg } from "./signs.mjs";

const { ivory, ink, sapin, copper, ember } = colours;
const narrow = (w) => w < 700;

// A wall of blocks, 16 bytes each. `data-block` lets the page read one back.
export function wall(w, h, text) {
  const unit = w / Math.max(4, Math.round(w / (narrow(w) ? 96 : 144)));
  const across = Math.round(w / unit);
  const down = Math.ceil(h / (unit / 2));
  const next = random(3);
  const taken = new Set();
  const place = (x, y) => x + "," + y;
  let block = 0;
  let body = "";
  for (let y = 0; y < down; y++) {
    for (let x = 0; x < across; x++) {
      if (taken.has(place(x, y))) continue;
      const room = x + 2 <= across && y + 2 <= down && !taken.has(place(x + 1, y));
      const k = room && next() > 0.6 ? 2 : 1;
      for (let i = 0; i < k * k; i++) taken.add(place(x + (i % k), y + Math.floor(i / k)));
      const size = (unit * k) / 16;
      let path = "";
      for (let j = 0; j < 8; j++)
        for (let i = 0; i < 16; i++)
          path += arch(x * unit + i * size, (y * unit) / 2 + j * size, size, signs(text, block * 16 + i, j));
      const q = next();
      const loud = k > 1 ? (q > 0.7 ? ember : ivory) : q > 0.75 ? "#3F8571" : q > 0.55 ? copper : "#BBAA98";
      body += `<g data-block="${block++}"><rect x="${x * unit}" y="${(y * unit) / 2}" width="${16 * size}" height="${8 * size}" fill="${ink}"/>${line(path, loud, size * 0.23)}</g>`;
    }
  }
  return svg(w, (down * unit) / 2, body);
}

// The first picture: the same text on a regular wall, and the mark showing
// through it. The mark takes the right side, or the top on a phone.
export function banner(w, h, text) {
  const size = narrow(w) ? 12 : 16;
  const wide = narrow(w) ? w * 0.94 : Math.min(w * 0.6, h * 1.2);
  const tall = (wide * 196) / 267;
  const left = narrow(w) ? w * 0.04 : w - wide - w * 0.02;
  const top = narrow(w) ? 10 : (h - tall) / 2;
  const shows = (x, y) => inMark((x - left) / wide, (y - top) / tall);
  const next = random(21);
  let count = 0;
  let body = "";
  const block = (x, y, s, small) => {
    let [plain, marked] = ["", ""];
    for (let j = 0; j < 8; j++) {
      for (let i = 0; i < 16; i++) {
        const path = arch(x + i * s, y + j * s, s, signs(text, count * 16 + i, j));
        if (shows(x + (i + 0.5) * s, y + (j + 0.5) * s)) marked += path;
        else plain += path;
      }
    }
    const q = next();
    const loud = q > 0.74 ? copper : q > 0.5 ? "#2F7A67" : q > 0.42 ? ember : "#85776A";
    const quiet = q > 0.8 ? "#8C3818" : q > 0.55 ? "#28604F" : "#5E534A";
    body += `<g data-block="${count++}"><rect x="${x}" y="${y}" width="${16 * s}" height="${8 * s}" fill="${ink}"/>` +
      `${line(plain, small ? loud : quiet, s * (small ? 0.22 : 0.15))}${line(marked, ivory, s * 0.36)}</g>`;
  };
  // A cell away from the mark is often cut in four.
  for (let y = 0; y < h; y += 8 * size) {
    for (let x = 0; x < w; x += 16 * size) {
      let near = false;
      for (let k = 0; k < 45; k++) near ||= shows(x + (k % 9) * 2 * size, y + Math.floor(k / 9) * 2 * size);
      if (near || next() < 0.25) block(x, y, size, false);
      else for (let k = 0; k < 4; k++) block(x + (k % 2) * 8 * size, y + (k >> 1) * 4 * size, size / 2, true);
    }
  }
  return svg(w, h, body);
}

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

// A section wears into the next one.
export function edge(w, colour, text) {
  const size = narrow(w) ? 12 : 16;
  const columns = Math.ceil(w / size);
  const rows = 9;
  const next = random(columns);
  let body = "";
  for (let j = 0; j < rows; j++) {
    let path = "";
    for (let i = 0; i < columns; i++)
      if (next() < (j + 1.2) / rows) path += arch(i * size, j * size, size, signs(text, (j * columns + i) >> 3, i & 7));
    body += line(path, colour, size * (0.12 + (0.5 * j) / rows));
  }
  return svg(columns * size, rows * size, body);
}
