// Everything drawn on the page is text: eight signs per byte, least significant
// bit first, as in a Q1_0 block. An arch up is a set bit, an arch down a cleared
// one. Shapes carry classes only: tokens/theme.css gives them their colours.
//
// - signs.mjs: the arch, and the patterns made of it.
// - wall.mjs: the wall behind the console, with the mark in it.
// - claims.mjs: the four claims, each with the movement that shows it.
export const CELL = 16;
export const bytes = (text) => new TextEncoder().encode(text);

export const bow = (x, y, up) => `M${x + 2} ${y + (up ? 12 : 4)}a6 6 0 0 ${up ? 1 : 0} 12 0`;
export const shape = (name, d) => (d ? `<path class="${name}" d="${d}"/>` : "");
export const svg = (columns, rows, body) =>
  `<svg viewBox="0 0 ${columns * CELL} ${rows * CELL}" aria-hidden="true">${body}</svg>`;

// A text in signs. A byte stands in a column of eight, or lies in a row with
// `down`. A place past the end of the text stays idle.
export function weave(data, { columns, rows, down = false, from = 0 }) {
  const paths = { idle: "", zero: "", one: "" };
  for (let y = 0; y < rows; y++) {
    for (let x = 0; x < columns; x++) {
      const [n, bit] = down ? [y * (columns >> 3) + (x >> 3), x & 7] : [(y >> 3) * columns + x, y & 7];
      const byte = data[from + n];
      const up = byte !== undefined && Boolean((byte >> bit) & 1);
      paths[byte === undefined ? "idle" : up ? "one" : "zero"] += bow(x * CELL, y * CELL, up);
    }
  }
  return svg(columns, rows, Object.entries(paths).map(([name, d]) => shape(name, d)).join(""));
}

// The same columns, one group each, for what moves byte by byte.
export const stack = (data, name) => Array.from(data, (byte, x) => {
  let [one, zero] = ["", ""];
  for (let bit = 0; bit < 8; bit++) {
    if ((byte >> bit) & 1) one += bow(0, bit * CELL, true);
    else zero += bow(0, bit * CELL, false);
  }
  return `<g transform="translate(${x * CELL} 0)"><g class="${name}">${shape("one", one)}${shape("zero", zero)}</g></g>`;
}).join("");

// One arch per unit: `parts` are [count, class], in order.
export function field(parts, columns) {
  let n = 0;
  const shapes = parts.map(([count, name]) => {
    let d = "";
    for (const end = n + count; n < end; n++) d += bow((n % columns) * CELL, Math.floor(n / columns) * CELL, true);
    return shape(name, d);
  });
  return svg(columns, Math.ceil(n / columns), shapes.join(""));
}
