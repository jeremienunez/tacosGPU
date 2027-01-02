// The closed pages of a block, read from their codes: the scores of their tokens, then what a
// head of queries takes from them, one group each. A piece holds whole pages; a page, the keys of
// every head of keys, then their values. The page of one head holds the means of its numbers and
// a scale for each line in 16 bits, then the codes of the lines, low bits first: in a code, the
// sign in the high bit, the rank of the size below. A line is `back(scale * level) + mean`.
override HEAD: u32;
override HEADS: u32;
override KEY_HEADS: u32;
override CONTEXT: u32;
override SCALE: f32;
override BITS: u32;
override SIZE_0: f32; override SIZE_1: f32;
override SIZE_2: f32; override SIZE_3: f32;
override SIZE_4: f32; override SIZE_5: f32;
override SIZE_6: f32; override SIZE_7: f32;

@group(0) @binding(0) var<storage, read> tokens: array<u32>;
// The queries of every head, then the same ones mixed as the keys were.
@group(0) @binding(1) var<storage, read> query: array<vec4f>;
@group(0) @binding(2) var<storage, read> folded: array<vec4f>;
@group(0) @binding(3) var<storage, read> closed: array<u32>;
@group(0) @binding(4) var<storage, read_write> shares: array<f32>;
// The sums of the lanes, then the means by the shares of their pages: from one piece to the next.
@group(0) @binding(5) var<storage, read_write> sums: array<vec4f>;
@group(0) @binding(6) var<storage, read_write> means: array<f32>;
// What each head takes, in the basis of the mix.
@group(0) @binding(7) var<storage, read_write> gathered: array<vec4f>;

const LANES = 128u;
const PAGE = 128u;
const FIRST = 4u;
const WORD_BITS = 32u;
const PLAN = 4u;
const SHARED = 512u;
// The first page of the piece, the closed pages of the text that it holds, the place after it.
var<workgroup> course: array<u32, PLAN>;
var<workgroup> parts: array<f32, LANES>;
var<workgroup> lanes: array<vec4f, SHARED>;

// The words of one page of one head, of one line of codes, and of the pages of all the heads.
fn page_words() -> u32 { return HEAD / 2u + PAGE / 2u + PAGE / WORD_BITS * HEAD * BITS; }
fn row_words() -> u32 { return HEAD * BITS / WORD_BITS; }
fn stride() -> u32 { return 2u * KEY_HEADS * page_words(); }
fn fours() -> u32 { return 8u / BITS; }
fn looked_at(head: u32) -> u32 { return head / (HEADS / KEY_HEADS); }
fn stands_at(head: u32) -> u32 { return HEADS * CONTEXT + HEADS + head; }

// The four codes that start at the low bits of `bits`.
fn codes_of(bits: u32) -> vec4u {
  return (vec4u(bits) >> (vec4u(0u, 1u, 2u, 3u) * BITS)) & vec4u((1u << BITS) - 1u);
}

// The sizes that four codes name, with their signs. The bits of a rank choose among the sizes by
// selections: no array is indexed.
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

// Where the piece stands in the text, written by one lane for all.
fn lay(head: u32, lane: u32) {
  if (lane == 0u) {
    let start = u32(shares[stands_at(head)]);
    let held = arrayLength(&closed) / stride();
    let whole = tokens[0] / PAGE;
    course[0] = start / PAGE;
    course[1] = min(held, whole - min(whole, start / PAGE));
    course[2] = start + held * PAGE;
  }
}

// The score of line `t` of the page of keys at `base`: its levels by the mixed query, by its
// scale, then what the mean of the page takes.
fn score_line(head: u32, t: u32, base: u32, place: u32, shift: f32) {
  let scale = unpack2x16float(closed[base + HEAD / 2u + t / 2u])[t % 2u];
  let codes = base + HEAD / 2u + PAGE / 2u + t * row_words();
  var along = 0.0;
  for (var word = 0u; word < row_words(); word++) {
    let bits = closed[codes + word];
    let at = head * (HEAD / 4u) + word * fours();
    for (var four = 0u; four < fours(); four++) {
      along += dot(levels_of(codes_of(bits >> (4u * BITS * four))), folded[at + four]);
    }
  }
  shares[head * CONTEXT + place] = (scale * along + shift) * SCALE;
}

// The query by the means of the page of keys at `base`.
fn mean_dot(head: u32, base: u32) -> f32 {
  var sum = 0.0;
  for (var i = 0u; i < HEAD / 4u; i++) {
    let low = unpack2x16float(closed[base + 2u * i]);
    let high = unpack2x16float(closed[base + 2u * i + 1u]);
    sum += dot(query[head * (HEAD / 4u) + i], vec4f(low, high));
  }
  return sum;
}

// The pages go by packets of one for each lane: a lane takes the mean of one page, then scores
// its line of every page of the packet.
@compute @workgroup_size(LANES)
fn score_pages(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let head = group.x;
  lay(head, lane);
  let first = workgroupUniformLoad(&course[0]);
  let count = workgroupUniformLoad(&course[1]);
  let own = looked_at(head) * page_words();
  for (var pack = 0u; pack < count; pack += LANES) {
    let pages = min(LANES, count - pack);
    if (lane < pages) { parts[lane] = mean_dot(head, (pack + lane) * stride() + own); }
    workgroupBarrier();
    for (var g = 0u; g < pages; g++) {
      let place = (first + pack + g) * PAGE + lane;
      score_line(head, lane, (pack + g) * stride() + own, place, parts[g]);
    }
    workgroupBarrier();
  }
  if (lane == 0u) { shares[stands_at(head)] = f32(course[2]); }
}

// The shares of the page at `start`, those of the first tokens left out: they are read in 16 bits.
fn page_share(head: u32, start: u32) -> f32 {
  var sum = 0.0;
  for (var t = select(0u, FIRST, start == 0u); t < PAGE; t++) {
    sum += shares[head * CONTEXT + start + t];
  }
  return sum;
}

// Add to `held` what the lines of this lane in the page of values at `base` give: its word of
// each, by the share and the scale of the line. `start` is the place of the first line.
fn add_codes(head: u32, lane: u32, base: u32, start: u32, held: ptr<function, array<vec4f, 4>>) {
  let words = row_words();
  for (var t = lane / words; t < PAGE; t += LANES / words) {
    let scale = unpack2x16float(closed[base + HEAD / 2u + t / 2u])[t % 2u];
    let weight = select(shares[head * CONTEXT + start + t] * scale, 0.0, start + t < FIRST);
    let bits = closed[base + HEAD / 2u + PAGE / 2u + t * words + lane % words];
    for (var four = 0u; four < fours(); four++) {
      (*held)[four] += weight * levels_of(codes_of(bits >> (4u * BITS * four)));
    }
  }
}

// A lane takes one word of the codes, in one line of every `row_words()`. Its sums go on from one
// piece to the next; the first piece writes its results even when it holds no page.
@compute @workgroup_size(LANES)
fn gather_pages(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let head = group.x;
  lay(head, lane);
  let first = workgroupUniformLoad(&course[0]);
  let count = workgroupUniformLoad(&course[1]);
  if (count > 0u || first == 0u) {
    let kept = (head * LANES + lane) * fours();
    let at = head * HEAD + 2u * lane;
    var held: array<vec4f, 4>;
    var mean = vec2f(0.0);
    if (first > 0u) {
      for (var four = 0u; four < fours(); four++) { held[four] = sums[kept + four]; }
      if (2u * lane < HEAD) { mean = vec2f(means[at], means[at + 1u]); }
    }
    for (var pack = 0u; pack < count; pack += LANES) {
      let pages = min(LANES, count - pack);
      if (lane < pages) { parts[lane] = page_share(head, (first + pack + lane) * PAGE); }
      workgroupBarrier();
      for (var g = 0u; g < pages; g++) {
        let base = (pack + g) * stride() + (KEY_HEADS + looked_at(head)) * page_words();
        add_codes(head, lane, base, (first + pack + g) * PAGE, &held);
        if (2u * lane < HEAD) { mean += parts[g] * unpack2x16float(closed[base + lane]); }
      }
      workgroupBarrier();
    }
    for (var four = 0u; four < fours(); four++) {
      sums[kept + four] = held[four];
      lanes[lane * 4u + four] = held[four];
    }
    if (2u * lane < HEAD) { means[at] = mean.x; means[at + 1u] = mean.y; }
    workgroupBarrier();
    // The lanes of one word add their sums: they stand `row_words()` apart.
    for (var half = LANES / 2u; half >= row_words(); half >>= 1u) {
      for (var four = 0u; four < fours() && lane < half; four++) {
        lanes[lane * 4u + four] += lanes[(lane + half) * 4u + four];
      }
      workgroupBarrier();
    }
    for (var four = 0u; four < fours() && lane < row_words(); four++) {
      gathered[head * (HEAD / 4u) + lane * fours() + four] = lanes[lane * 4u + four];
    }
  }
  if (lane == 0u) { shares[stands_at(head)] = f32(course[2]); }
}
