// One Q1_0 block on screen: 16 bytes of text as 128 signs. The page turns the
// arches in place when the bytes change.
import { colours } from "./signs.mjs";

const encoder = new TextEncoder();
const { ivory, ember } = colours;

// The first 16 bytes of a text, never half a character, and the letter over
// each column. Short texts end in spaces.
export function pack(text) {
  const bytes = [];
  const letters = [];
  for (const letter of text) {
    const part = encoder.encode(letter);
    if (bytes.length + part.length > 16) break;
    part.forEach((byte, i) => {
      bytes.push(byte);
      letters.push(i ? "" : letter);
    });
  }
  while (bytes.length < 16) {
    bytes.push(32);
    letters.push("");
  }
  return { bytes, letters };
}

// The longest end of a text that fits one block.
export function tail(text) {
  const letters = [...text.slice(-16)];
  while (encoder.encode(letters.join("")).length > 16) letters.shift();
  return letters.join("");
}

export function mount(parent, { bar = false } = {}) {
  const at = (i) => 32 + i * 36 + 18;
  const row = (y, name) =>
    `<g class="${name}">` + Array.from({ length: 16 }, (_, i) => `<text x="${at(i)}" y="${y}"></text>`).join("") + "</g>";
  let turns = "";
  for (let i = 0; i < 16; i++)
    for (let j = 0; j < 8; j++)
      turns += `<g transform="translate(${at(i)} ${76 + j * 36})"><path class="turn" d="M-13 8a13 13 0 0 1 26 0"/></g>`;
  const scale = `<path d="M32 396H541" stroke="${ivory}" stroke-width="18"/><path d="M547 396H608" stroke="${ember}" stroke-width="18"/>`;
  parent.innerHTML =
    `<svg viewBox="0 0 640 ${bar ? 424 : 388}" fill="none" role="img" aria-label="128 signs in 16 columns, one column per byte">` +
    row(42, "letters") + `<g stroke-width="7.5">${turns}</g>` + row(374, "bytes") + (bar ? scale : "") + "</svg>";
  const [letters, values] = ["letters", "bytes"].map((name) => parent.querySelectorAll(`.${name} text`));
  const paths = parent.querySelectorAll(".turn");
  return (text) => {
    const packed = pack(text);
    packed.bytes.forEach((byte, i) => {
      letters[i].textContent = packed.letters[i];
      values[i].textContent = byte.toString(16).padStart(2, "0");
      for (let j = 0; j < 8; j++) {
        const up = (byte >> j) & 1;
        paths[i * 8 + j].style.transform = `scaleY(${up ? 1 : -1})`;
        paths[i * 8 + j].style.stroke = up ? ivory : ember;
      }
    });
  };
}
