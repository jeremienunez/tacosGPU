// Fixed order. The second sweep brackets stripe transitions and partial tails.
// Both overlap at 448, 480 and 511 for independent timing checks.
const main = [15,32,33,128,129,256,288,320,352,384,416,448,480,511];
const tail = [447,448,449,479,480,481,484,496,508,510,511,512];

export function sweep(option) {
  if (option === undefined) return {lengths:main, prefix:"attention"};
  if (option === "--tail") return {lengths:tail, prefix:"tail"};
  throw Error("Expected --tail or no sweep option");
}

export const checks = [...new Set([512,1,2,31,127,255,257,...main,...tail])];
