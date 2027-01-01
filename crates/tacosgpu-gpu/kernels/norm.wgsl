// A row brought to a mean square of one, then multiplied by its gains.
override WIDTH: u32;
override EPSILON: f32;

@group(0) @binding(0) var<storage, read> row: array<f32>;
@group(0) @binding(1) var<storage, read> gain: array<f32>;
@group(0) @binding(2) var<storage, read_write> normed: array<f32>;

const LANES = 128u;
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
  let factor = inverseSqrt(sum_of(lane, squares) / f32(WIDTH) + EPSILON);
  for (var i = lane; i < WIDTH; i += LANES) { normed[i] = row[i] * factor * gain[i]; }
}
