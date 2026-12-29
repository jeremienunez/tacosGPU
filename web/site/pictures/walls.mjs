// Walls of text in signs: across the first screen, at the foot of the page, and
// between two sections. Widths are in CSS pixels. `data-block` lets the page read
// a block of 16 bytes back.
import { arch, colours, inMark, line, narrow, random, signs, svg } from "./signs.mjs";

const { ivory, ink, copper, ember } = colours;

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
