// What the heads of a recurrent block have read: each one is normalized, then opened by its
// gate, and goes where the output table expects it.
override STATE: u32;
override KEY_HEADS: u32;
override VALUE_HEADS: u32;
// 1 when the file holds the columns of the output table grouped by key head.
override GROUPED: u32;
override EPSILON: f32;

@group(0) @binding(0) var<storage, read> reads: array<f32>;
@group(0) @binding(1) var<storage, read> gates: array<f32>;
@group(0) @binding(2) var<storage, read> gain: array<f32>;
@group(0) @binding(3) var<storage, read_write> mixed: array<f32>;

// Past this exponent a 32-bit float is infinite.
const FARTHEST = 88.0;
var<workgroup> lanes: array<f32, STATE>;

fn sum_of(lane: u32, value: f32) -> f32 {
  lanes[lane] = value;
  workgroupBarrier();
  for (var half = STATE / 2u; half > 0u; half >>= 1u) {
    if (lane < half) { lanes[lane] = lanes[lane] + lanes[lane + half]; }
    workgroupBarrier();
  }
  return lanes[0];
}

@compute @workgroup_size(STATE)
fn heads(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let head = group.x;
  let own = head * STATE + lane;
  let factor = inverseSqrt(sum_of(lane, reads[own] * reads[own]) / f32(STATE) + EPSILON);
  let grouped = head % KEY_HEADS * (VALUE_HEADS / KEY_HEADS) + head / KEY_HEADS;
  let place = select(head, grouped, GROUPED == 1u);
  let gate = gates[own];
  mixed[place * STATE + lane] = reads[own] * factor * gain[lane] * gate / (1.0 + exp(min(-gate, FARTHEST)));
}
