// Queries and keys of an attention block: each head is normalized, then all its values are
// turned by the angles of the position of the token. The queries stay in their row. The keys and
// the values of the token go to the piece of the text that has its place.
override HEAD: u32;
override HEADS: u32;
override KEY_HEADS: u32;
override EPSILON: f32;

// The place of the token, a fault, the place after the piece of keys and values that receives
// the token, the place where the submission starts.
@group(0) @binding(0) var<storage, read> tokens: array<u32>;
// The queries of every head, its keys, then its values.
@group(0) @binding(1) var<storage, read_write> projected: array<f32>;
@group(0) @binding(2) var<storage, read> query_gain: array<f32>;
@group(0) @binding(3) var<storage, read> key_gain: array<f32>;
// For each place of the context and each pair of values: a cosine, then a sine.
@group(0) @binding(4) var<storage, read> turns: array<vec2f>;
@group(0) @binding(5) var<storage, read_write> kv: array<f32>;

const LANES = 64u;
// The places of a stripe: first their keys, the same value of each place side by side, then
// their values, where each head keeps its places side by side.
const STRIPE = 32u;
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

// The keys of one place, then its values.
fn row() -> u32 { return 2u * KEY_HEADS * HEAD; }
fn key_at(place: u32, value: u32) -> u32 {
  return place / STRIPE * STRIPE * row() + value * STRIPE + place % STRIPE;
}
fn value_at(place: u32, head: u32, value: u32) -> u32 {
  let inside = (KEY_HEADS + head) * STRIPE + place % STRIPE;
  return place / STRIPE * STRIPE * row() + inside * HEAD + value;
}

// A lane takes two values of a head, the same one of each half.
@compute @workgroup_size(LANES)
fn positions(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let pairs = HEAD / 2u;
  let inside = lane < pairs;
  let first = group.x * HEAD + lane;
  var own = vec2f(0.0);
  if (inside) { own = vec2f(projected[first], projected[first + pairs]); }
  let factor = inverseSqrt(sum_of(lane, own.x * own.x + own.y * own.y) * (1.0 / f32(HEAD)) + EPSILON);
  if (!inside) { return; }
  let queries = group.x < HEADS;
  var gain = vec2f(0.0);
  if (queries) {
    gain = vec2f(query_gain[lane], query_gain[lane + pairs]);
  } else {
    gain = vec2f(key_gain[lane], key_gain[lane + pairs]);
  }
  let value = own * factor * gain;
  let turn = turns[tokens[0] * pairs + lane];
  let turned = vec2f(value.x * turn.x - value.y * turn.y, value.x * turn.y + value.y * turn.x);
  if (queries) {
    projected[first] = turned.x;
    projected[first + pairs] = turned.y;
    return;
  }
  // Blocks may hold the text in other pieces. They still share the place where this one ends,
  // and its length gives its start.
  let place = tokens[0] + arrayLength(&kv) / row() - tokens[2];
  let head = group.x - HEADS;
  kv[key_at(place, head * HEAD + lane)] = turned.x;
  kv[key_at(place, head * HEAD + lane + pairs)] = turned.y;
  let values = first + KEY_HEADS * HEAD;
  kv[value_at(place, head, lane)] = projected[values];
  kv[value_at(place, head, lane + pairs)] = projected[values + pairs];
}
