// A row brought to a mean square of one, then multiplied by its gains. Squares that have no
// finite sum would leave a row of zeros: they raise the fault of the text instead. The second axis
// of the groups is the rank of the token in a batch, zero for one token: its rows come after those
// of the first one, and the gains serve them all.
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
fn norm(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let first = group.y * WIDTH;
  var squares = 0.0;
  for (var i = lane; i < WIDTH; i += LANES) { squares += row[first + i] * row[first + i]; }
  let sum = sum_of(lane, squares);
  if (lane == 0u && (bitcast<u32>(sum) & INFINITE) == INFINITE) { raise_fault(group.y); }
  let factor = inverseSqrt(sum / f32(WIDTH) + EPSILON);
  for (var i = lane; i < WIDTH; i += LANES) { normed[first + i] = row[first + i] * factor * gain[i]; }
}
