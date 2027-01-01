// Activations rounded to 8 bits, 32 values to a scale: the rule `int8/32` of docs/HYBRID.md.
//
// A step is the magnitude times 127, divided by the largest one of its 32, rounded to the
// nearest whole number, half way to the even one. The scale is the largest magnitude divided
// by 127, rounded once to 32 bits. Both are computed on the bits of the values, in whole
// numbers: every card gives the bits of the processor, very small values included.
//
// A block of 128 values takes nine rows of four words, one word for 32 values: seven planes of
// magnitudes, lowest first, the signs, the scales. An infinite value, or one that is no
// number, would be lost by a rounding: it raises the fault of the text instead. The second axis of
// the groups is the rank of the token in a batch, zero for one token: its row and its planes come
// after those of the first one.
override VALUES: u32;

struct Tokens { place: u32, fault: atomic<u32> }

@group(0) @binding(0) var<storage, read> row: array<u32>;
@group(0) @binding(1) var<storage, read_write> packed: array<u32>;
@group(0) @binding(2) var<storage, read_write> tokens: Tokens;

const LANES = 16u;
const SHARED = 32u;
const LEVELS = 127u;
const PLANES = 8u;
const MAGNITUDE = 0x7fffffffu;
const INFINITE = 0x7f800000u;
// A float: its fraction and the bit that a normal number leaves out, then its power, then its sign.
const FRACTION = 0x7fffffu;
const LEADING = 0x800000u;
const POWER_AT = 23u;
const SIGN_AT = 31u;
// Under this power of two between a value and the largest one, a step is null.
const FARTHEST = 8u;

// Raises the fault of the text: the place of the token, plus one. The word is zero without a
// fault, and keeps the smallest place: a later token of a batch may raise it first. The lanes that
// find one in the same call all write the same word.
fn raise_fault(token: u32) {
  let raised = tokens.place + token + 1u;
  var held = atomicLoad(&tokens.fault);
  while (held == 0u || held > raised) {
    let swapped = atomicCompareExchangeWeak(&tokens.fault, held, raised);
    if (swapped.exchanged) { return; }
    held = swapped.old_value;
  }
}

// The whole number that the bits hold, and its power of two: one less than stored when it is
// not normal.
fn exponent_of(bits: u32) -> u32 { return max(bits >> POWER_AT, 1u); }
fn whole_of(bits: u32) -> u32 { return (bits & FRACTION) | select(0u, LEADING, bits >= LEADING); }

// The step of a magnitude under the largest one, which is not null.
fn step_of(bits: u32, peak: u32) -> u32 {
  let apart = exponent_of(peak) - exponent_of(bits);
  if (apart > FARTHEST) { return 0u; }
  let over = whole_of(bits) * LEVELS;
  let under = whole_of(peak) << apart;
  let level = over / under;
  let rest = over % under;
  let short = under - rest;
  return level + select(0u, 1u, rest > short || (rest == short && level % 2u == 1u));
}

// The bits of the largest magnitude divided by 127.
fn scale_of(peak: u32) -> u32 {
  if (peak == 0u) { return 0u; }
  let over = whole_of(peak) << 8u;
  let quotient = over / LEVELS;
  // Bits of the quotient after the last one that is kept, more of them under the normal numbers.
  let power = i32(exponent_of(peak)) - 8 + i32(firstLeadingBit(quotient)) - i32(POWER_AT);
  let spare = firstLeadingBit(quotient) - POWER_AT + u32(max(1 - power, 0));
  let kept = quotient >> spare;
  let rest = quotient - (kept << spare);
  let half = 1u << (spare - 1u);
  let exact = over % LEVELS == 0u;
  let up = rest > half || (rest == half && (!exact || kept % 2u == 1u));
  let base = select(0u, (u32(power) << POWER_AT) - LEADING, power >= 1);
  return base + kept + select(0u, 1u, up);
}

// The largest magnitude of the 32 values from `start` on. One that is not finite raises the fault
// of its token, and counts as null.
fn peak_of(start: u32, token: u32) -> u32 {
  var peak = 0u;
  for (var i = 0u; i < SHARED; i++) { peak = max(peak, row[start + i] & MAGNITUDE); }
  if (peak >= INFINITE) {
    raise_fault(token);
    peak = 0u;
  }
  return peak;
}

// The step of a value, without its sign: null when all 32 of its group are.
fn level_of(bits: u32, peak: u32) -> u32 {
  var level = 0u;
  if (peak > 0u) { level = step_of(bits & MAGNITUDE, peak); }
  return level;
}

@compute @workgroup_size(LANES)
fn pack(@builtin(global_invocation_id) id: vec3u) {
  let first = id.x * SHARED;
  if (first >= VALUES) { return; }
  let start = id.y * VALUES + first;
  let peak = peak_of(start, id.y);
  var planes: array<u32, PLANES>;
  for (var i = 0u; i < SHARED; i++) {
    let bits = row[start + i];
    let level = level_of(bits, peak);
    for (var plane = 0u; plane < PLANES - 1u; plane++) { planes[plane] |= ((level >> plane) & 1u) << i; }
    planes[PLANES - 1u] |= (bits >> SIGN_AT) << i;
  }
  // A row of a token takes nine words for each 32 values.
  let place = id.y * (VALUES / SHARED * (PLANES + 1u)) + id.x / 4u * (PLANES + 1u) * 4u + id.x % 4u;
  for (var plane = 0u; plane < PLANES; plane++) { packed[place + 4u * plane] = planes[plane]; }
  packed[place + 4u * PLANES] = scale_of(peak);
}
