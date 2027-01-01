// The memory of a recurrent block, for the tokens of a batch in their order: what `recurrence`
// does for one token, in a loop over the most tokens of a batch, so that no barrier waits on how
// many are there. A token past the count runs its sums and writes nothing. The rows of a token
// come after those of the one before it, and the memory goes from one to the next.
override STATE: u32;
override KEY_HEADS: u32;
override SCALE: f32;
override EPSILON: f32;
// The heads of values, and the values of the projection of one token.
override VALUE_HEADS: u32;
override PROJECTED: u32;
// The most tokens of a batch.
override BATCH: u32;

// For each token: the queries of every key head, their keys, then the values of every value head.
@group(0) @binding(0) var<storage, read> projected: array<f32>;
// For each token and head: the share that is kept, then the share that is written.
@group(0) @binding(1) var<storage, read> rates: array<vec2f>;
@group(0) @binding(2) var<storage, read_write> memory: array<f32>;
@group(0) @binding(3) var<storage, read_write> reads: array<f32>;
// The tokens of the batch.
@group(0) @binding(4) var<storage, read> count: u32;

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
fn batch_recurrence(@builtin(workgroup_id) group: vec3u,
                    @builtin(local_invocation_index) lane: u32) {
  let head = group.x;
  let shared_by = head % KEY_HEADS * STATE + lane;
  let column = head * STATE * STATE + lane;
  let own = head * STATE + lane;
  for (var token = 0u; token < BATCH; token++) {
    let start = token * PROJECTED;
    let query = projected[start + shared_by];
    let key = projected[start + KEY_HEADS * STATE + shared_by];
    let squares = max(sum_of(lane, vec2f(query * query, key * key)), vec2f(EPSILON * EPSILON));
    let factors = inverseSqrt(squares);
    unit[lane] = vec2f(query * SCALE, key) * factors;
    workgroupBarrier();
    if (token < count) {
      let rate = rates[token * VALUE_HEADS + head];
      var found = 0.0;
      for (var i = 0u; i < STATE; i++) { found += unit[i].y * memory[column + STATE * i]; }
      let change = (projected[start + 2u * KEY_HEADS * STATE + own] - rate.x * found) * rate.y;
      var read = 0.0;
      for (var i = 0u; i < STATE; i++) {
        let value = rate.x * memory[column + STATE * i] + change * unit[i].y;
        memory[column + STATE * i] = value;
        read += unit[i].x * value;
      }
      reads[token * VALUE_HEADS * STATE + own] = read;
    }
  }
}
