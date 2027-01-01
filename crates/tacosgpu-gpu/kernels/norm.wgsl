// A row brought to a mean square of one, then multiplied by its gains. Squares that have no
// finite sum would leave a row of zeros: they raise the fault of the text instead.
override WIDTH: u32;
override EPSILON: f32;

struct Tokens { place: u32, fault: atomic<u32> }

@group(0) @binding(0) var<storage, read> row: array<f32>;
@group(0) @binding(1) var<storage, read> gain: array<f32>;
@group(0) @binding(2) var<storage, read_write> normed: array<f32>;
@group(0) @binding(3) var<storage, read_write> tokens: Tokens;

const LANES = 128u;
const INFINITE = 0x7f800000u;
var<workgroup> lanes: array<f32, LANES>;

fn sum_of(lane: u32, value: f32) -> f32 {
  lanes[lane] = value;
  workgroupBarrier();
  for (var half = LANES / 2u; half > 0u; half >>= 1u) {
    if (lane < half) { lanes[lane] = lanes[lane] + lanes[lane + half]; }
    workgroupBarrier();
  }
  return lanes[0];
}

@compute @workgroup_size(LANES)
fn norm(@builtin(local_invocation_index) lane: u32) {
  var squares = 0.0;
  for (var i = lane; i < WIDTH; i += LANES) { squares += row[i] * row[i]; }
  let sum = sum_of(lane, squares);
  if (lane == 0u && (bitcast<u32>(sum) & INFINITE) == INFINITE) { atomicStore(&tokens.fault, 1u); }
  let factor = inverseSqrt(sum / f32(WIDTH) + EPSILON);
  for (var i = lane; i < WIDTH; i += LANES) { normed[i] = row[i] * factor * gain[i]; }
}
