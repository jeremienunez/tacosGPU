// The chat in signs: eight per byte, as everything else on the page. Each part
// says what it spells, and its room in columns comes from tokens/layout.css.
import { CELL, bytes, shape, stack, svg, weave } from "../pictures/signs.mjs";

const BITS = 8;
const LOOM_ROWS = 2;
// The largest arch of the menu, and room for its stroke.
const REACH = 64;
const STROKE = 2;

export const columns = (node) => Number(getComputedStyle(node).getPropertyValue("--columns"));
export const warp = (node) => Number(getComputedStyle(node).getPropertyValue("--warp"));

// An answer: its last bytes, one to a column.
export const frieze = (text, across) => weave(bytes(text).slice(-across), { columns: across, rows: BITS });

// An exchange that is over: its first bytes in one row, eight signs each.
export const hem = (text, across) => weave(bytes(text).slice(0, across / BITS), { columns: across, rows: 1, down: true });

// What is being typed: the last bytes that two rows can hold.
export const loom = (text, across) =>
  weave(bytes(text).slice((-across * LOOM_ROWS) / BITS), { columns: across, rows: LOOM_ROWS, down: true });

// A question that the engine is reading: each byte is a group, so that light can
// pass from one to the next.
export const reading = (text, across) => svg(across, BITS, stack(bytes(text).slice(0, across), "read"));

// One arch per model, on one floor. The area is the weight of the file.
export function weights(models, own) {
  const [largest, ...others] = models.toSorted((a, b) => b.bytes - a.bytes);
  const arches = [largest, ...others].map((model) => {
    const r = REACH * Math.sqrt(model.bytes / largest.bytes);
    const [left, floor] = [REACH + STROKE - r, REACH + STROKE].map((value) => value.toFixed(2));
    return shape(model === own ? "own" : "far", `M${left} ${floor}a${r.toFixed(2)} ${r.toFixed(2)} 0 0 1 ${(2 * r).toFixed(2)} 0`);
  });
  return svg((2 * (REACH + STROKE)) / CELL, (REACH + STROKE) / CELL, arches.join(""));
}
