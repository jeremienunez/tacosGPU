// A page of a block that just filled, coded: the means of its numbers, then for each line its
// codes and the scale that brings their levels nearest to it. The token has moved the place on:
// the page is the one before it. In the piece, a page holds the keys of every head of keys, then
// their values; the page of one head, its means and its scales in 16 bits, then the codes.
override HEAD: u32;
override KEY_HEADS: u32;
override BITS: u32;
// One over the square root of the values of a head.
override SCALE: f32;
override SIZE_0: f32; override SIZE_1: f32;
override SIZE_2: f32; override SIZE_3: f32;
override SIZE_4: f32; override SIZE_5: f32;
override SIZE_6: f32; override SIZE_7: f32;
override CUT_0: f32; override CUT_1: f32;
override CUT_2: f32; override CUT_3: f32;
override CUT_4: f32; override CUT_5: f32;
override CUT_6: f32;

@group(0) @binding(0) var<storage, read> tokens: array<u32>;
@group(0) @binding(1) var<storage, read> open: array<u32>;
// One or minus one for each value of a head.
@group(0) @binding(2) var<storage, read> signs: array<f32>;
@group(0) @binding(3) var<storage, read_write> closed: array<u32>;

const LANES = 128u;
const PAGE = 128u;
const WORD_BITS = 32u;
const HELD = 512u;
// Added to the mean square of a line, so that a line of zeros has a spread.
const FLOOR = 1e-30;
// The largest number of 16 bits: a larger one would be infinite.
const LARGEST_HALF = 65504.0;
// Two lines of a head, one after the other.
var<workgroup> held: array<f32, HELD>;
var<workgroup> lanes: array<vec4f, LANES>;

// The words of one page of one head, of one line of codes, and of the pages of all the heads.
fn page_words() -> u32 { return HEAD / 2u + PAGE / 2u + PAGE / WORD_BITS * HEAD * BITS; }
fn row_words() -> u32 { return HEAD * BITS / WORD_BITS; }
fn stride() -> u32 { return 2u * KEY_HEADS * page_words(); }
fn fours() -> u32 { return 8u / BITS; }

// Where the page of the head of rank `rank`, keys then values, starts in the piece. The piece
// ends where the words of the text say, and its length gives its start.
fn head_at(rank: u32) -> u32 {
  let page = tokens[0] / PAGE - 1u;
  let index = page + arrayLength(&closed) / stride() - tokens[2] / PAGE;
  return index * stride() + rank * page_words();
}

// Where the line `t` of the head of rank `rank` starts in `open`: the keys of every line, then
// their values.
fn line_at(rank: u32, t: u32) -> u32 {
  let line = rank / KEY_HEADS * PAGE + t;
  return line * KEY_HEADS * (HEAD / 2u) + rank % KEY_HEADS * (HEAD / 2u);
}

fn halves(v: vec2f) -> u32 {
  return pack2x16float(clamp(v, vec2f(-LARGEST_HALF), vec2f(LARGEST_HALF)));
}

fn sum_of(lane: u32, value: vec4f) -> vec4f {
  lanes[lane] = value;
  workgroupBarrier();
  for (var half = LANES / 2u; half > 0u; half >>= 1u) {
    if (lane < half) { lanes[lane] += lanes[lane + half]; }
    workgroupBarrier();
  }
  let total = lanes[0];
  workgroupBarrier();
  return total;
}

// Both lines of `held` turned by the matrix of Walsh-Hadamard, as `rotation.wgsl` turns a row:
// one lane writes both values of a pair, and the scale comes after.
fn turn(lane: u32) {
  workgroupBarrier();
  for (var half = 1u; half < HEAD; half *= 2u) {
    for (var pair = lane; pair < HEAD; pair += LANES) {
      let low = pair + pair / half * half;
      let left = held[low];
      let right = held[low + half];
      held[low] = left + right;
      held[low + half] = left - right;
    }
    workgroupBarrier();
  }
}

// The codes of four numbers of a line of this spread: the rank of each size among the cuts, and
// its sign in the high bit.
fn code_of(x: vec4f, spread: f32) -> vec4u {
  let size = abs(x) / spread;
  let one = vec4u(1u);
  var rank = select(vec4u(0u), one, vec4f(CUT_0) < size);
  rank += select(vec4u(0u), one, vec4f(CUT_1) < size);
  rank += select(vec4u(0u), one, vec4f(CUT_2) < size) + select(vec4u(0u), one, vec4f(CUT_3) < size);
  rank += select(vec4u(0u), one, vec4f(CUT_4) < size) + select(vec4u(0u), one, vec4f(CUT_5) < size);
  rank += select(vec4u(0u), one, vec4f(CUT_6) < size);
  return rank + select(vec4u(0u), vec4u(1u << (BITS - 1u)), x < vec4f(0.0));
}

// The sizes that four codes name, with their signs, as `closed.wgsl` reads them.
fn levels_of(codes: vec4u) -> vec4f {
  let high_bit = vec4u(1u << (BITS - 1u));
  let rank = codes & (high_bit - vec4u(1u));
  let one = (rank & vec4u(1u)) != vec4u(0u);
  let two = (rank & vec4u(2u)) != vec4u(0u);
  let low = select(select(vec4f(SIZE_0), vec4f(SIZE_1), one),
                   select(vec4f(SIZE_2), vec4f(SIZE_3), one), two);
  let high = select(select(vec4f(SIZE_4), vec4f(SIZE_5), one),
                    select(vec4f(SIZE_6), vec4f(SIZE_7), one), two);
  let size = select(low, high, (rank & vec4u(4u)) != vec4u(0u));
  return select(size, -size, (codes & high_bit) != vec4u(0u));
}

// One group for each head of keys, then of values: a lane adds up two numbers over the lines.
@compute @workgroup_size(LANES)
fn page_mean(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  if (2u * lane < HEAD) {
    var sum = vec2f(0.0);
    for (var t = 0u; t < PAGE; t++) { sum += unpack2x16float(open[line_at(group.x, t) + lane]); }
    closed[head_at(group.x) + lane] = halves(sum / f32(PAGE));
  }
}

// One group codes two lines of a head, whose scales share a word: `group.x` is the pair of
// lines, `group.y` the head, keys then values.
@compute @workgroup_size(LANES)
fn page_close(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let base = head_at(group.y);
  let lines = line_at(group.y, 2u * group.x);
  let apart = KEY_HEADS * (HEAD / 2u);
  // Each number less its mean, read in 16 bits as the scores read it, by its sign.
  for (var i = lane; i < HEAD; i += LANES) {
    let mean = unpack2x16float(closed[base + i / 2u])[i % 2u];
    for (var r = 0u; r < 2u; r++) {
      let value = unpack2x16float(open[lines + r * apart + i / 2u])[i % 2u];
      held[r * HEAD + i] = (value - mean) * signs[i];
    }
  }
  turn(lane);
  var squares = vec4f(0.0);
  for (var i = lane; i < HEAD; i += LANES) {
    let both = vec2f(held[i], held[HEAD + i]) * SCALE;
    squares += vec4f(both * both, 0.0, 0.0);
  }
  let spread = sqrt(sum_of(lane, squares).xy / f32(HEAD) + FLOOR);
  // A lane takes one word of codes of one of the two lines, four codes at a time.
  let words = row_words();
  var fit = vec4f(0.0);
  if (lane < 2u * words) {
    let r = lane / words;
    let word = lane % words;
    var bits = 0u;
    var along = 0.0;
    var squared = 0.0;
    for (var four = 0u; four < fours(); four++) {
      let at = r * HEAD + (word * fours() + four) * 4u;
      let x = vec4f(held[at], held[at + 1u], held[at + 2u], held[at + 3u]) * SCALE;
      let codes = code_of(x, spread[r]);
      let placed = codes << (vec4u(0u, 1u, 2u, 3u) * BITS);
      bits |= (placed.x | placed.y | placed.z | placed.w) << (4u * BITS * four);
      let level = levels_of(codes);
      along += dot(level, x);
      squared += dot(level, level);
    }
    closed[base + HEAD / 2u + PAGE / 2u + (2u * group.x + r) * words + word] = bits;
    fit = select(vec4f(0.0, 0.0, along, squared), vec4f(along, squared, 0.0, 0.0), r == 0u);
  }
  let whole = sum_of(lane, fit);
  if (lane == 0u) { closed[base + HEAD / 2u + group.x] = halves(whole.xz / whole.yw); }
}
