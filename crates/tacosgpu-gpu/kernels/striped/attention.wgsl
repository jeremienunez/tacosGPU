// What one token takes from the tokens that it sees, head by head, where the keys are laid by
// stripes of 32 places.
//
// One group works for one head of queries. The keys and values of a text are a list of pieces,
// one buffer each, in the order of the text. With one piece `attention` does it all. With
// several: `score` on each piece that holds a token, `share` once, `mix` on each of these
// pieces. Both ways add the same terms in the same order.
//
// `shares` holds one share for each place of the context, head after head; then the sum of each
// head; then the place where each head stands among the pieces, a whole number that is 0 between
// two tokens.
override HEAD: u32;
override HEADS: u32;
override KEY_HEADS: u32;
override CONTEXT: u32;
override SCALE: f32;

@group(0) @binding(0) var<storage, read> tokens: array<u32>;
// The queries of every head come first.
@group(0) @binding(1) var<storage, read> projected: array<f32>;
@group(0) @binding(2) var<storage, read> kv: array<f32>;
@group(0) @binding(3) var<storage, read_write> shares: array<f32>;
@group(0) @binding(4) var<storage, read_write> mixed: array<f32>;

const LANES = 128u;
const LOWEST = -3.4e38;
// The places of a stripe: first their keys, the same value of each place side by side, then
// their values, where each head keeps its places side by side.
const STRIPE = 32u;
var<workgroup> lanes: array<f32, LANES>;
var<workgroup> query: array<f32, LANES>;

// The tokens that the token sees, itself among them and last.
fn seen() -> u32 { return tokens[0] + 1u; }
// The keys of one place, then its values.
fn row() -> u32 { return 2u * KEY_HEADS * HEAD; }
// The head of keys that a head of queries looks at.
fn looked_at(head: u32) -> u32 { return head / (HEADS / KEY_HEADS); }
fn key_at(place: u32, value: u32) -> u32 {
  return place / STRIPE * STRIPE * row() + value * STRIPE + place % STRIPE;
}
fn value_at(place: u32, head: u32, value: u32) -> u32 {
  let inside = (KEY_HEADS + head) * STRIPE + place % STRIPE;
  return place / STRIPE * STRIPE * row() + inside * HEAD + value;
}
// Where the sum of a head is kept, and the place where it stands.
fn sum_at(head: u32) -> u32 { return HEADS * CONTEXT + head; }
fn stands_at(head: u32) -> u32 { return HEADS * CONTEXT + HEADS + head; }
// The last place, excluded, of the piece that starts at `start`.
fn end_from(start: u32) -> u32 { return min(start + arrayLength(&kv) / row(), seen()); }

fn sum_of(lane: u32, value: f32) -> f32 {
  lanes[lane] = value;
  workgroupBarrier();
  for (var half = LANES / 2u; half > 0u; half >>= 1u) {
    if (lane < half) { lanes[lane] = lanes[lane] + lanes[lane + half]; }
    workgroupBarrier();
  }
  let total = lanes[0];
  workgroupBarrier();
  return total;
}

fn highest_of(lane: u32, value: f32) -> f32 {
  lanes[lane] = value;
  workgroupBarrier();
  for (var half = LANES / 2u; half > 0u; half >>= 1u) {
    if (lane < half) { lanes[lane] = max(lanes[lane], lanes[lane + half]); }
    workgroupBarrier();
  }
  let highest = lanes[0];
  workgroupBarrier();
  return highest;
}

// The query of the head, where every lane reads it.
fn take_query(head: u32, lane: u32) {
  if (lane < HEAD) { query[lane] = projected[head * HEAD + lane]; }
  workgroupBarrier();
}

// A lane takes one place in 128, from the start of the piece: whichever lane writes a score, it
// is the same. Gives its highest one.
fn score_places(head: u32, lane: u32, start: u32, end: u32) -> f32 {
  let first = looked_at(head) * HEAD;
  var highest = LOWEST;
  for (var place = start + lane; place < end; place += LANES) {
    let keys = key_at(place - start, first);
    var score = 0.0;
    for (var i = 0u; i < HEAD; i++) { score += query[i] * kv[keys + i * STRIPE]; }
    score *= SCALE;
    shares[head * CONTEXT + place] = score;
    highest = max(highest, score);
  }
  return highest;
}

// Turn scores into shares, before their division. A lane takes one place in 128, counted from
// the start of the text: the sum adds the same terms in the same order for any pieces. Gives it.
fn share_places(head: u32, lane: u32, highest: f32) -> f32 {
  var sum = 0.0;
  for (var place = lane; place < seen(); place += LANES) {
    let share = exp(shares[head * CONTEXT + place] - highest);
    shares[head * CONTEXT + place] = share;
    sum += share;
  }
  return sum;
}

// A lane takes one value of the head, over every place.
fn mix_places(head: u32, lane: u32, start: u32, end: u32, before: f32) -> f32 {
  var value = before;
  for (var place = start; place < end; place++) {
    value += shares[head * CONTEXT + place] * kv[value_at(place - start, looked_at(head), lane)];
  }
  return value;
}

@compute @workgroup_size(LANES)
fn attention(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let head = group.x;
  take_query(head, lane);
  let highest = highest_of(lane, score_places(head, lane, 0u, seen()));
  let part = 1.0 / sum_of(lane, share_places(head, lane, highest));
  storageBarrier();
  if (lane < HEAD) { mixed[HEAD * head + lane] = mix_places(head, lane, 0u, seen(), 0.0) * part; }
}

@compute @workgroup_size(LANES)
fn score(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let head = group.x;
  let start = u32(shares[stands_at(head)]);
  let end = end_from(start);
  take_query(head, lane);
  let highest = score_places(head, lane, start, end);
  storageBarrier();
  if (lane == 0u) { shares[stands_at(head)] = f32(end); }
}

@compute @workgroup_size(LANES)
fn share(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let head = group.x;
  var highest = LOWEST;
  for (var place = lane; place < seen(); place += LANES) {
    highest = max(highest, shares[head * CONTEXT + place]);
  }
  highest = highest_of(lane, highest);
  let sum = sum_of(lane, share_places(head, lane, highest));
  if (lane == 0u) {
    shares[sum_at(head)] = sum;
    shares[stands_at(head)] = 0.0;
  }
}

@compute @workgroup_size(LANES)
fn mix(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let head = group.x;
  let start = u32(shares[stands_at(head)]);
  let end = end_from(start);
  let last = end == seen();
  if (lane < HEAD) {
    let at = HEAD * head + lane;
    var value = 0.0;
    if (start > 0u) { value = mixed[at]; }
    value = mix_places(head, lane, start, end, value);
    mixed[at] = select(value, value * (1.0 / shares[sum_at(head)]), last);
  }
  storageBarrier();
  if (lane == 0u) { shares[stands_at(head)] = select(f32(end), 0.0, last); }
}
