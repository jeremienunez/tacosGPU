// What one token takes from the tokens that it sees, head by head.
//
// One group works for one head of queries. The keys and values of a text are a list of
// pieces, one buffer each, in the order of the text; a place holds the keys of one token,
// then its values. With one piece `attention` does it all. With several: `score` on each
// piece that holds a token, `share` once, `mix` on each of these pieces. Both ways add the
// same terms in the same order.
//
// `shares` holds one share for each place of the context, head after head; then the sum of
// each head; then the place where each head stands among the pieces, a whole number that
// is 0 between two tokens.
override HEAD: u32;
override HEADS: u32;
override KEY_HEADS: u32;
override CONTEXT: u32;
override SCALE: f32;

@group(0) @binding(0) var<storage, read> tokens: array<u32>;
@group(0) @binding(1) var<storage, read> query: array<vec4f>;
@group(0) @binding(2) var<storage, read> projected: array<f32>;
@group(0) @binding(3) var<storage, read> kv: array<vec4f>;
@group(0) @binding(4) var<storage, read_write> shares: array<f32>;
@group(0) @binding(5) var<storage, read_write> mixed: array<f32>;

const LANES = 128u;
const LOWEST = -3.4e38;
// Past this exponent a 32-bit float is infinite.
const FARTHEST = 88.0;
var<workgroup> lanes: array<f32, LANES>;

// The tokens that the token sees, itself among them and last.
fn seen() -> u32 { return tokens[0] + 1u; }
// Vectors of four values: in one place, then where the keys of a head of queries start in it.
fn row() -> u32 { return KEY_HEADS * HEAD / 2u; }
fn shared_by(head: u32) -> u32 { return head / (HEADS / KEY_HEADS) * (HEAD / 4u); }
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

// A lane takes one place in 128, from the start of the piece: whichever lane writes a score, it
// is the same. Gives its highest one.
fn score_places(head: u32, lane: u32, start: u32, end: u32) -> f32 {
  var highest = LOWEST;
  for (var place = start + lane; place < end; place += LANES) {
    let key = (place - start) * row() + shared_by(head);
    var score = 0.0;
    for (var i = 0u; i < HEAD / 4u; i++) {
      score += dot(query[head * (HEAD / 4u) + i], kv[key + i]);
    }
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

// A lane takes two values of the head, over every place.
fn mix_places(head: u32, lane: u32, start: u32, end: u32, before: vec2f) -> vec2f {
  var value = before;
  for (var place = start; place < end; place++) {
    let four = kv[(place - start) * row() + row() / 2u + shared_by(head) + lane / 2u];
    value += select(four.xy, four.zw, lane % 2u == 1u) * shares[head * CONTEXT + place];
  }
  return value;
}

fn leave(head: u32, lane: u32, value: vec2f, sum: f32) {
  for (var i = 0u; i < 2u; i++) {
    let at = 2u * lane + i;
    let gate = projected[2u * HEAD * head + HEAD + at];
    mixed[HEAD * head + at] = value[i] / sum / (1.0 + exp(min(-gate, FARTHEST)));
  }
}

@compute @workgroup_size(LANES)
fn attention(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let head = group.x;
  let highest = highest_of(lane, score_places(head, lane, 0u, seen()));
  let sum = sum_of(lane, share_places(head, lane, highest));
  storageBarrier();
  if (2u * lane < HEAD) {
    leave(head, lane, mix_places(head, lane, 0u, seen(), vec2f(0.0)), sum);
  }
}

@compute @workgroup_size(LANES)
fn score(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let head = group.x;
  let start = u32(shares[stands_at(head)]);
  let end = end_from(start);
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
  if (2u * lane < HEAD) {
    let at = HEAD * head + 2u * lane;
    var value = vec2f(0.0);
    if (start > 0u) { value = vec2f(mixed[at], mixed[at + 1u]); }
    value = mix_places(head, lane, start, end, value);
    if (last) {
      leave(head, lane, value, shares[sum_at(head)]);
    } else {
      mixed[at] = value.x;
      mixed[at + 1u] = value.y;
    }
  }
  storageBarrier();
  if (lane == 0u) { shares[stands_at(head)] = select(f32(end), 0.0, last); }
}
