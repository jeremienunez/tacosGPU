// A row brought to the form that the binary tables take. One group takes 256 values, and a lane
// four of them. A value that is infinite, or no number, raises the fault of the text.
struct Tokens { place: u32, fault: atomic<u32> }

// The bits of each value.
@group(0) @binding(0) var<storage, read> row: array<u32>;
@group(0) @binding(1) var<storage, read_write> planes: array<vec4u>;
@group(0) @binding(1) var<storage, read_write> eights: array<f32>;
@group(0) @binding(2) var<storage, read_write> tokens: Tokens;

const LANES = 64u;
// The values of a lane, and the lanes of the 32 values that share one scale.
const TOGETHER = 4u;
const UNIT = 8u;
// The units of a block of 128 values, and those of a group.
const BLOCK = 4u;
const UNITS = 8u;
// The rows of a packed block, four words each, one word for 32 values: seven planes of
// magnitudes, lowest first, the signs, the scales, then the sums of the magnitudes.
const MAGNITUDES = 7u;
const PACKED = 10u;
const LEVELS = 127.0;
const SIGN = 128u;
const INFINITE = 0x7f800000u;
// Under this a largest value counts as null.
const LEAST = 1e-30;
// Four bytes at once: the lowest bit of each, then the product that brings them side by side.
const LOWEST = 0x01010101u;
const GATHER = 0x01020408u;
const GATHERED = 24u;
// Two sums at once, 16 bits each.
const EVEN = 0x007f007fu;
const HALF = 16u;
const LOW = 0xffffu;
const BYTE = 8u;

var<workgroup> largest: array<f32, LANES>;
var<workgroup> levels: array<u32, LANES>;
var<workgroup> masks: array<u32, LANES>;
var<workgroup> scales: array<f32, UNITS>;
var<workgroup> sums_of_levels: array<u32, UNITS>;

// Raises the fault of the text: the place of the token, plus one. The fault of an earlier token
// stays. The lanes that find one in the same call all write the same word.
fn raise_fault() {
  if (atomicLoad(&tokens.fault) == 0u) { atomicStore(&tokens.fault, tokens.place + 1u); }
}

// The four values of a lane. They are judged on their bits: a card may take for granted that no
// number is infinite.
fn four_of(lane: u32) -> vec4f {
  let first = lane * TOGETHER;
  let bits = vec4u(row[first], row[first + 1u], row[first + 2u], row[first + 3u]);
  if (any((bits & vec4u(INFINITE)) == vec4u(INFINITE))) { raise_fault(); }
  return bitcast<vec4f>(bits);
}

@compute @workgroup_size(LANES)
fn pack(@builtin(global_invocation_id) id: vec3u, @builtin(workgroup_id) group: vec3u,
        @builtin(local_invocation_index) lane: u32) {
  let unit = lane / UNIT;
  let plane = lane % UNIT;
  let values = four_of(id.x);
  let sizes = abs(values);
  largest[lane] = max(max(sizes.x, sizes.y), max(sizes.z, sizes.w));
  workgroupBarrier();
  var high = 0.0;
  for (var i = 0u; i < UNIT; i++) { high = max(high, largest[unit * UNIT + i]); }
  let steps = vec4u(min(round(sizes * (LEVELS / max(high, LEAST))), vec4f(LEVELS)));
  let signed = steps | select(vec4u(0u), vec4u(SIGN), values < vec4f(0.0));
  levels[lane] = signed.x | (signed.y << BYTE) | (signed.z << (2u * BYTE)) | (signed.w << (3u * BYTE));
  workgroupBarrier();
  // Each lane takes one bit of the 32 bytes of its unit.
  var mask = 0u;
  var sum = 0u;
  for (var i = 0u; i < UNIT; i++) {
    let bytes = levels[unit * UNIT + i];
    mask |= ((((bytes >> plane) & LOWEST) * GATHER) >> GATHERED) << (TOGETHER * i);
    sum += (bytes & EVEN) + ((bytes >> BYTE) & EVEN);
  }
  masks[lane] = mask;
  if (plane == 0u) {
    scales[unit] = high / LEVELS;
    sums_of_levels[unit] = (sum & LOW) + (sum >> HALF);
  }
  workgroupBarrier();
  // Two blocks leave the group, by eight lanes each.
  let block = lane / UNIT;
  if (block < UNITS / BLOCK) {
    let first = block * BLOCK;
    let at = (group.x * (UNITS / BLOCK) + block) * PACKED;
    let bits = first * UNIT + plane;
    planes[at + plane] =
      vec4u(masks[bits], masks[bits + UNIT], masks[bits + 2u * UNIT], masks[bits + 3u * UNIT]);
    if (plane == MAGNITUDES) {
      planes[at + MAGNITUDES + 1u] =
        bitcast<vec4u>(vec4f(scales[first], scales[first + 1u], scales[first + 2u], scales[first + 3u]));
      planes[at + MAGNITUDES + 2u] =
        vec4u(sums_of_levels[first], sums_of_levels[first + 1u], sums_of_levels[first + 2u],
              sums_of_levels[first + 3u]);
    }
  }
}

// The sums of four values for the eight choices of signs that leave the last one as it is. The
// eight others are their opposites.
@compute @workgroup_size(LANES)
fn sums(@builtin(global_invocation_id) id: vec3u) {
  let values = four_of(id.x);
  for (var signs = 0u; signs < 8u; signs++) {
    let three = select(-values.xyz, values.xyz, (vec3u(signs) & vec3u(1u, 2u, 4u)) != vec3u(0u));
    eights[id.x * 8u + signs] = ((three.x + three.y) + three.z) + values.w;
  }
}
