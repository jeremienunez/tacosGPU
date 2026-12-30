// The chat in signs: eight per byte, as everything else on the page. The room in
// columns comes from tokens/layout.css.
import { bytes, weave } from "../pictures/signs.mjs";

const BITS = 8;

export const columns = (node) => Number(getComputedStyle(node).getPropertyValue("--columns"));

// An answer: its last bytes in one row, eight signs each.
export const hem = (text, across) => weave(bytes(text).slice(-across / BITS), { columns: across, rows: 1, down: true });
