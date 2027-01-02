// Queries and keys of an attention block: each head is normalized, then its first values are
// turned by the angles of the position of the token. `keys` also keeps the keys and the values
// of the token, in the piece of the cache that has its place; `keep_half` keeps them in 16 bits,
// in the page that fills of a block that closes its pages.
//
// The angles come from the processor, for the positions of one submission: a card is only
// promised the precision of a cosine near zero.
override HEAD: u32;
override ROTARY: u32;
override EPSILON: f32;
override KEY_HEADS: u32;

// The place of the token, a fault, the place after the piece of keys and values that receives
// the token, the place where the submission starts.
@group(0) @binding(0) var<storage, read> tokens: array<u32>;
@group(0) @binding(1) var<storage, read> projected: array<f32>;
@group(0) @binding(2) var<storage, read> gain: array<f32>;
// For each token of the submission and each pair of values: a cosine, then a sine.
@group(0) @binding(3) var<storage, read> turns: array<vec2f>;
@group(0) @binding(4) var<storage, read_write> query: array<f32>;
@group(0) @binding(5) var<storage, read> values: array<f32>;
// A place holds the keys of one token, then its values.
@group(0) @binding(6) var<storage, read_write> kv: array<f32>;
// The keys of the lines of the page that fills, their values, then those of the first tokens. A
// line is one token: its heads one after the other, two numbers to a word, the first in the low
// bits.
@group(0) @binding(7) var<storage, read_write> open: array<u32>;

// The lines of the page that fills, and the first tokens that stay beside it.
const PAGE = 128u;
const FIRST = 4u;
// The largest number of 16 bits: a larger one would be infinite.
const LARGEST_HALF = 65504.0;

var<workgroup> lanes: array<f32, HEAD>;
var<workgroup> kept: array<f32, HEAD>;

fn sum_of(lane: u32, value: f32) -> f32 {
  lanes[lane] = value;
  workgroupBarrier();
  for (var half = HEAD / 2u; half > 0u; half >>= 1u) {
    if (lane < half) { lanes[lane] = lanes[lane] + lanes[lane + half]; }
    workgroupBarrier();
  }
  return lanes[0];
}

// One value of the head that starts at `first`: the two halves of the turned values go by pairs.
fn turned(first: u32, lane: u32) -> f32 {
  let own = projected[first + lane];
  let factor = inverseSqrt(sum_of(lane, own * own) / f32(HEAD) + EPSILON);
  let value = own * factor * gain[lane];
  if (lane >= ROTARY) { return value; }
  let pairs = ROTARY / 2u;
  let second = lane >= pairs;
  let other = select(lane + pairs, lane - pairs, second);
  let paired = projected[first + other] * factor * gain[other];
  let turn = turns[(tokens[0] - tokens[3]) * pairs + lane % pairs];
  return value * turn.x + select(-paired, paired, second) * turn.y;
}

// The row of a head of queries holds its queries, then its gates.
@compute @workgroup_size(HEAD)
fn queries(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  query[group.x * HEAD + lane] = turned(2u * group.x * HEAD, lane);
}

@compute @workgroup_size(HEAD)
fn keys(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let own = group.x * HEAD + lane;
  let row = 2u * KEY_HEADS * HEAD;
  // Once a card has refused to join two pieces in one block, blocks hold the text in other
  // pieces. They still share the place where this one ends, and its length gives its start.
  let place = (tokens[0] + arrayLength(&kv) / row - tokens[2]) * row;
  kv[place + own] = turned(group.x * HEAD, lane);
  kv[place + KEY_HEADS * HEAD + own] = values[own];
}

fn halves(v: vec2f) -> u32 {
  return pack2x16float(clamp(v, vec2f(-LARGEST_HALF), vec2f(LARGEST_HALF)));
}

// The keys of a head are turned into the group, then a lane of the first half writes two of
// them in one word, and two of the values. The first tokens are written beside the page too.
@compute @workgroup_size(HEAD)
fn keep_half(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  kept[lane] = turned(group.x * HEAD, lane);
  workgroupBarrier();
  if (2u * lane < HEAD) {
    let own = group.x * HEAD + 2u * lane;
    let key = halves(vec2f(kept[2u * lane], kept[2u * lane + 1u]));
    let value = halves(vec2f(values[own], values[own + 1u]));
    let line = KEY_HEADS * HEAD / 2u;
    let word = group.x * (HEAD / 2u) + lane;
    let place = tokens[0] % PAGE * line + word;
    open[place] = key;
    open[PAGE * line + place] = value;
    if (tokens[0] < FIRST) {
      let early = (2u * PAGE + tokens[0]) * line + word;
      open[early] = key;
      open[FIRST * line + early] = value;
    }
  }
}
