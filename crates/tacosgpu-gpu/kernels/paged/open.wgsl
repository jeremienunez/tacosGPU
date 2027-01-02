// The page of a block that fills, and the first tokens of the text, both read in 16 bits: the
// scores of their tokens, then what a head of queries takes from them, added to what the closed
// pages gave. One group works for one head of queries.
//
// `open` holds the keys of the 128 lines of the page, then their values, then the keys of the
// first tokens and their values. A line is one token: its heads one after the other, two numbers
// to a word, the first in the low bits.
override HEAD: u32;
override HEADS: u32;
override KEY_HEADS: u32;
override CONTEXT: u32;
override SCALE: f32;

@group(0) @binding(0) var<storage, read> tokens: array<u32>;
@group(0) @binding(1) var<storage, read> query: array<vec4f>;
@group(0) @binding(2) var<storage, read> open: array<u32>;
// As in `attention.wgsl`: the shares, the sum of each head, the place where each one stands.
@group(0) @binding(3) var<storage, read_write> shares: array<f32>;
// For each head its queries, then its gates.
@group(0) @binding(4) var<storage, read> projected: array<f32>;
// What the closed pages give to each head: their codes back in the plain basis, and their means.
@group(0) @binding(5) var<storage, read> unfolded: array<f32>;
@group(0) @binding(6) var<storage, read> means: array<f32>;
@group(0) @binding(7) var<storage, read_write> mixed: array<f32>;

const LANES = 128u;
const PAGE = 128u;
const FIRST = 4u;
// Past this exponent a 32-bit float is infinite.
const FARTHEST = 88.0;

// The words of one line, and where a head of queries starts in it.
fn row_words() -> u32 { return KEY_HEADS * HEAD / 2u; }
fn looked_at(head: u32) -> u32 { return head / (HEADS / KEY_HEADS) * (HEAD / 2u); }
fn sum_at(head: u32) -> u32 { return HEADS * CONTEXT + head; }
fn stands_at(head: u32) -> u32 { return HEADS * CONTEXT + HEADS + head; }

// The product of the queries of a head and of the keys that start at `key`.
fn key_dot(head: u32, key: u32) -> f32 {
  var score = 0.0;
  for (var i = 0u; i < HEAD / 4u; i++) {
    let low = unpack2x16float(open[key + 2u * i]);
    let high = unpack2x16float(open[key + 2u * i + 1u]);
    score += dot(query[head * (HEAD / 4u) + i], vec4f(low, high));
  }
  return score;
}

fn leave(head: u32, lane: u32, value: vec2f, sum: f32) {
  for (var i = 0u; i < 2u; i++) {
    let at = 2u * lane + i;
    let gate = projected[2u * HEAD * head + HEAD + at];
    mixed[HEAD * head + at] = value[i] / sum / (1.0 + exp(min(-gate, FARTHEST)));
  }
}

// A lane takes one line of the page that fills, up to the token. Once a page is closed, the first
// lanes also take the first tokens, whose page is read here in place of its codes.
@compute @workgroup_size(LANES)
fn score_open(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let head = group.x;
  let base = tokens[0] / PAGE * PAGE;
  let own = looked_at(head);
  if (lane <= tokens[0] % PAGE) {
    shares[head * CONTEXT + base + lane] = key_dot(head, lane * row_words() + own) * SCALE;
  }
  if (base > 0u && lane < FIRST) {
    shares[head * CONTEXT + lane] = key_dot(head, (2u * PAGE + lane) * row_words() + own) * SCALE;
  }
}

// A lane takes two values of the head: what the closed pages gave, then the first tokens and the
// page that fills, each by its share. Then the gates open, as in `attention.wgsl`.
@compute @workgroup_size(LANES)
fn leave_open(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let head = group.x;
  let base = tokens[0] / PAGE * PAGE;
  if (2u * lane < HEAD) {
    let at = HEAD * head + 2u * lane;
    let word = looked_at(head) + lane;
    var value = vec2f(unfolded[at], unfolded[at + 1u]) + vec2f(means[at], means[at + 1u]);
    for (var r = 0u; r < FIRST && base > 0u; r++) {
      let first = (2u * PAGE + FIRST + r) * row_words() + word;
      value += unpack2x16float(open[first]) * shares[head * CONTEXT + r];
    }
    for (var t = 0u; t <= tokens[0] % PAGE; t++) {
      let own = (PAGE + t) * row_words() + word;
      value += unpack2x16float(open[own]) * shares[head * CONTEXT + base + t];
    }
    leave(head, lane, value, shares[sum_at(head)]);
  }
  if (lane == 0u) { shares[stands_at(head)] = 0.0; }
}
