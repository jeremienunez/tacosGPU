// The next token: the highest score, and the smallest token when several have it. `shortlist`
// keeps the best of each 512 scores, `winner` the best of these and writes it after the text.
// `next` goes to the next token of a prompt, which is known. A score that is infinite or no
// number raises the fault of the text, which names the first place that has one.
override VOCABULARY: u32;
// The groups of `shortlist`.
override GROUPS: u32;

struct Tokens {
  place: u32,
  fault: atomic<u32>,
  // The place after the piece of keys and values that receives the token, and the place where
  // the submission starts.
  piece: u32,
  start: u32,
  ids: array<u32>,
}
@group(0) @binding(0) var<storage, read_write> tokens: Tokens;
// The bits of each score.
@group(0) @binding(1) var<storage, read> logits: array<u32>;
// The bits of a score, and its token.
@group(0) @binding(2) var<storage, read_write> winners: array<vec2u>;

const LANES = 256u;
// The scores that one group of `shortlist` compares.
const TOGETHER = 512u;
const INFINITE = 0x7f800000u;
// The lowest score, of no token: every other one is better.
const NOBODY = vec2u(0xff7fffffu, 0xffffffffu);
var<workgroup> best: array<vec2u, LANES>;

// Raises the fault of the text: the place of the token, plus one. The fault of an earlier token
// stays. The lanes that find one in the same call all write the same word.
fn raise_fault() {
  if (atomicLoad(&tokens.fault) == 0u) { atomicStore(&tokens.fault, tokens.place + 1u); }
}

fn better(a: vec2u, b: vec2u) -> vec2u {
  let x = bitcast<f32>(a.x);
  let y = bitcast<f32>(b.x);
  return select(a, b, y > x || (y == x && b.y < a.y));
}

// Leaves the best of all the lanes in the first one.
fn keep_best(lane: u32, own: vec2u) {
  best[lane] = own;
  workgroupBarrier();
  for (var half = LANES / 2u; half > 0u; half >>= 1u) {
    if (lane < half) { best[lane] = better(best[lane], best[lane + half]); }
    workgroupBarrier();
  }
}

@compute @workgroup_size(LANES)
fn shortlist(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  var own = NOBODY;
  for (var i = lane; i < TOGETHER; i += LANES) {
    let token = group.x * TOGETHER + i;
    if (token < VOCABULARY) {
      let score = logits[token];
      if ((score & INFINITE) == INFINITE) { raise_fault(); }
      own = better(own, vec2u(score, token));
    }
  }
  keep_best(lane, own);
  if (lane == 0u) { winners[group.x] = best[0]; }
}

@compute @workgroup_size(LANES)
fn winner(@builtin(local_invocation_index) lane: u32) {
  var own = NOBODY;
  for (var i = lane; i < GROUPS; i += LANES) { own = better(own, winners[i]); }
  keep_best(lane, own);
  if (lane == 0u) {
    tokens.place += 1u;
    tokens.ids[tokens.place] = best[0].y;
  }
}

@compute @workgroup_size(1)
fn next() {
  tokens.place += 1u;
}
