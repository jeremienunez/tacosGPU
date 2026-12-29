// Everything drawn on the site is text: eight signs per byte, least significant
// bit first, as in a Q1_0 block. An arch up is a set bit, an arch down a cleared one.
//
// - signs.mjs: the arch, the colours and the FOLD mark, for the other files.
// - walls.mjs: walls of text.
// - diagrams.mjs: pictures where each arch counts for something.
// - block.mjs: one block of 128 signs that turns with a text.
export const colours = { ivory: "#FCF4EC", ink: "#201E1B", sapin: "#17604F", copper: "#AB390B", ember: "#E0703F" };
export const narrow = (width) => width < 700;
const short = (n) => +n.toFixed(1);

export function arch(x, y, size, up) {
  const r = short(0.37 * size);
  const from = short(x + 0.13 * size) + " " + short(y + (up ? 0.76 : 0.24) * size);
  return `M${from}a${r} ${r} 0 0 ${up ? 1 : 0} ${short(0.74 * size)} 0`;
}

export const line = (path, colour, width) =>
  path && `<path d="${path}" stroke="${colour}" stroke-width="${short(width)}"/>`;

export const svg = (w, h, body) =>
  `<svg viewBox="0 0 ${short(w)} ${short(h)}" width="${short(w)}" height="${short(h)}" fill="none" aria-hidden="true">${body}</svg>`;

export const signs = (bytes, column, row) => (bytes[column % bytes.length] >> row) & 1;

// Same pictures on every visit.
export function random(seed) {
  let a = seed;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// The FOLD mark of docs/assets/readme/mark-ivory.svg, sampled on 112 × 82 cells.
const WIDTH = 112;
const HEIGHT = 82;
const sampled = `
AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA
AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA//8DAAAAAAAAAAAAAPj//z8AAAAAAAAAAACA/////wMAAAAAAAAAAOD/////
DwAAAAAAAAAA/P////9/AAAAAAAAAAD///////8AAAAAAAAAwP///////wMAAAAAAADw////////DwAAAAAAAPz///////8fAAAA
AAAA/v///////38AAAAAAID//////////wAAAAAAwP//////////AQAAAADg////HwD+//8DAAAAAPj//38AAMD//wcAAAAA/P//
BwAAAPz/DwAAAAD+//8BAAAA8P8PAAAAAP//PwAAAADA/x8AAACA//8PAPD/DwD/PwAAAMD//wOA////APw/AAAA4P//AfD///8H
8H8AAADw/38A/P///x/gfwAAAPj/HwD/////f4D/AAAA/P8PwP//////Af8AAAD+/wfw//////8H/gAAAP7/A/z//////x/8AQAA
//8A/v//////P/gBAID/f4D///////9/8AEAgP8/wP/////////wAwDA/x/g//8/AMD//+EDAOD/H/D//wcAAPz/wwMA4P8P+P//
AAAA4P+HAwDw/wf8/z8AAACA/48DAPD/A/7/DwD4DwD8HwMA+P8B//8DwP//AfgfAwD8/4H//wD4//8P4D8CAPz/wP9/AP///3/A
fwIA/H/A/z/A/////wF/AAD+f+D/D+D/////A/4AAP4/8P8H+P////8P/AAA/z/w/wP8/////z/4AAD/H/j/Af//////f/ABAP8f
/P+A////////4AGA/w/8f8D////////hAYD/D/5/4P///////8MDgP8H/j/w////////hwPA/wf/H/j//wHA//+PA8D/A/8f+P8/
AAD//x8DwP8D/w/8/w8AAPz/PwPA/4P/B/7/BwAA+P8/AuD/gf8H/v8BAADg/38C4P+B/wP//wAAAMD/fwDg/8H/g/9/AAAAgP//
AOD/wf+D/z8AAAAA//8A4P/A/8H/HwAAAAD//wDg/+D/wf8fAAAAAP7/AeD/4P/A/w8AAAAA/v8B8P/g/+D/BwAAAAD8/wHw/+D/
4P8HAAAAAPz/A/D/4P/g/wMAAAAA+P8D8P/gf/D/AwAAAAD4/wPw//B/8P8BAAAAAPD/A/B/8H/w/wEAAAAA8P8D8H/wf/D/AQAA
AADw/wPwf/B/+P8BAAAAAPD/A/B/8H/4/wAAAAAA8P8H8H/wf/j/AAAAAADw/wfwf/B/+P8AAAAAAOD/B/B/8H/4/wAAAAAA4P8H
8H/wP/j/AAAAAADg/wcAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA
AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=
`;
const cells = Uint8Array.from(atob(sampled.replace(/\s/g, "")), (c) => c.charCodeAt());

export function inMark(u, v) {
  const x = Math.floor(u * WIDTH);
  const y = Math.floor(v * HEIGHT);
  if (x < 0 || y < 0 || x >= WIDTH || y >= HEIGHT) return false;
  const n = y * WIDTH + x;
  return ((cells[n >> 3] >> (n & 7)) & 1) === 1;
}
