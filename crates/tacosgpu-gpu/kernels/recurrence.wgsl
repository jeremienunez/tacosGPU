// The memory of a recurrent block: a square for each value head, one row for each key and one
// column for each value. One group owns one head. It keeps a share of the square, corrects what
// the key finds there towards the value, and reads the square with the query.
override STATE: u32;
override KEY_HEADS: u32;
override SCALE: f32;
override EPSILON: f32;

// The queries of every key head, then their keys, then the values of every value head.
@group(0) @binding(0) var<storage, read> projected: array<f32>;
// For each head: the share that is kept, then the share that is written.
@group(0) @binding(1) var<storage, read> rates: array<vec2f>;
@group(0) @binding(2) var<storage, read_write> memory: array<f32>;
@group(0) @binding(3) var<storage, read_write> reads: array<f32>;

var<workgroup> lanes: array<vec2f, STATE>;
// The query and the key of the head, each divided by its length, or by EPSILON when it is shorter.
var<workgroup> unit: array<vec2f, STATE>;

fn sum_of(lane: u32, value: vec2f) -> vec2f {
  lanes[lane] = value;
  workgroupBarrier();
  for (var half = STATE / 2u; half > 0u; half >>= 1u) {
    if (lane < half) { lanes[lane] = lanes[lane] + lanes[lane + half]; }
    workgroupBarrier();
  }
  return lanes[0];
}

@compute @workgroup_size(STATE)
fn recurrence(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let head = group.x;
  let shared_by = head % KEY_HEADS * STATE + lane;
  let query = projected[shared_by];
  let key = projected[KEY_HEADS * STATE + shared_by];
  let squares = max(sum_of(lane, vec2f(query * query, key * key)), vec2f(EPSILON * EPSILON));
  let factors = inverseSqrt(squares);
  unit[lane] = vec2f(query * SCALE, key) * factors;
  workgroupBarrier();
  let rate = rates[head];
  let column = head * STATE * STATE + lane;
  var found = 0.0;
  for (var i = 0u; i < STATE; i++) { found += unit[i].y * memory[column + STATE * i]; }
  let own = head * STATE + lane;
  let change = (projected[2u * KEY_HEADS * STATE + own] - rate.x * found) * rate.y;
  var read = 0.0;
  for (var i = 0u; i < STATE; i++) {
    let value = rate.x * memory[column + STATE * i] + change * unit[i].y;
    memory[column + STATE * i] = value;
    read += unit[i].x * value;
  }
  reads[own] = read;
}
