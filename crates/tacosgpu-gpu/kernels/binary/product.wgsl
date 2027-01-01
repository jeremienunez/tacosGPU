// A binary table multiplied by a row, in one of its two forms. A team of 4 or 16 lanes computes
// two rows of the table, which share what it reads of the row: a lane takes one block of 128
// columns in as many. A table with more groups than one axis takes is spread over two.
override ROWS: u32;
// The blocks of one row of the table.
override WIDTH: u32;
// What becomes of the values: 0 when they take the place of the row that receives them, 1 when
// they are added to it, 2 when the first half opens the second one.
override MODE: u32;
// The lanes of a team.
override LANES: u32;

@group(0) @binding(0) var<storage, read> planes: array<vec4u>;
@group(0) @binding(0) var<storage, read> eights: array<f32>;
// Four words of signs for each block of the table, then the scales, two in a word.
@group(0) @binding(1) var<storage, read> table: array<vec4u>;
@group(0) @binding(2) var<storage, read_write> given: array<f32>;

const GROUP = 64u;
const ADDED = 1u;
const GATED = 2u;
// The lanes of the larger team.
const MANY = 16u;
// The rows of a packed block: seven planes of magnitudes, lowest first, the signs, the scales,
// then the sums of the magnitudes.
const MAGNITUDES = 7u;
const PACKED = 10u;
// The sums of a block: eight for each four values, so 64 for a word of signs.
const SUMS = 256u;
const WORD = 64u;
// Past this exponent a 32-bit float is infinite.
const FARTHEST = 88.0;
var<workgroup> parts: array<vec2f, GROUP>;

fn scale_of(cell: u32) -> f32 {
  return unpack2x16float(table[ROWS * WIDTH + cell / 8u][cell / 2u % 4u])[cell % 2u];
}

// One block of the table against one block of the row: twice the magnitudes of the values that
// stay positive, less the sum of them all.
fn of_planes(cell: u32, block: u32) -> f32 {
  let at = block * PACKED;
  let plus = table[cell] ^ planes[at + MAGNITUDES];
  let one = vec4u(1u);
  var sum = countOneBits(plus & planes[at + 6u]);
  sum = (sum << one) + countOneBits(plus & planes[at + 5u]);
  sum = (sum << one) + countOneBits(plus & planes[at + 4u]);
  sum = (sum << one) + countOneBits(plus & planes[at + 3u]);
  sum = (sum << one) + countOneBits(plus & planes[at + 2u]);
  sum = (sum << one) + countOneBits(plus & planes[at + 1u]);
  sum = (sum << one) + countOneBits(plus & planes[at]);
  let whole = vec4i((sum << one) - planes[at + MAGNITUDES + 2u]);
  return dot(vec4f(whole), bitcast<vec4f>(planes[at + MAGNITUDES + 1u]));
}

// Four signs at once pick one of eight sums, or its opposite.
fn of_sums(cell: u32, block: u32) -> f32 {
  let signs = table[cell];
  var four = vec4f(0.0);
  for (var i = 0u; i < 8u; i++) {
    let picked = signs >> vec4u(4u * i);
    let opposite = (picked & vec4u(8u)) == vec4u(0u);
    let which = (picked & vec4u(7u)) ^ select(vec4u(0u), vec4u(7u), opposite);
    let at = vec4u(block * SUMS + 8u * i) + vec4u(0u, WORD, 2u * WORD, 3u * WORD) + which;
    let value = vec4f(eights[at.x], eights[at.y], eights[at.z], eights[at.w]);
    four += select(value, -value, opposite);
  }
  return (four.x + four.y) + (four.z + four.w);
}

// The two rows of a team. Past the last one there is nothing to compute: the answer is ROWS.
fn rows_of(lane: u32, group: vec3u, groups: vec3u) -> vec2u {
  let pair = (group.y * groups.x + group.x) * (GROUP / LANES) + lane / LANES;
  if (pair >= (ROWS + 1u) / 2u) { return vec2u(ROWS); }
  if (MODE == GATED) { return vec2u(pair, pair + ROWS / 2u); }
  return vec2u(2u * pair, 2u * pair + 1u);
}

// The parts of a team added up, and left where they go.
fn leave(lane: u32, rows: vec2u, part: vec2f) {
  parts[lane] = part;
  workgroupBarrier();
  let own = lane % LANES;
  if (LANES == MANY) {
    if (own < 4u) { parts[lane] += parts[lane + 4u] + parts[lane + 8u] + parts[lane + (MANY - 4u)]; }
    workgroupBarrier();
  }
  if (own > 0u || rows.x >= ROWS) { return; }
  let sum = parts[lane] + parts[lane + 1u] + parts[lane + 2u] + parts[lane + 3u];
  if (MODE == GATED) {
    given[rows.x] = sum.x / (1.0 + exp(min(-sum.x, FARTHEST))) * sum.y;
    return;
  }
  if (MODE == ADDED) { given[rows.x] += sum.x; } else { given[rows.x] = sum.x; }
  if (rows.y < ROWS) {
    if (MODE == ADDED) { given[rows.y] += sum.y; } else { given[rows.y] = sum.y; }
  }
}

@compute @workgroup_size(GROUP)
fn product(@builtin(workgroup_id) group: vec3u, @builtin(num_workgroups) groups: vec3u,
           @builtin(local_invocation_index) lane: u32) {
  let rows = rows_of(lane, group, groups);
  var part = vec2f(0.0);
  for (var block = lane % LANES; block < WIDTH; block += LANES) {
    let cells = rows * WIDTH + block;
    if (rows.x < ROWS) { part.x += scale_of(cells.x) * of_planes(cells.x, block); }
    if (rows.y < ROWS) { part.y += scale_of(cells.y) * of_planes(cells.y, block); }
  }
  leave(lane, rows, part);
}

@compute @workgroup_size(GROUP)
fn product_of_sums(@builtin(workgroup_id) group: vec3u, @builtin(num_workgroups) groups: vec3u,
                   @builtin(local_invocation_index) lane: u32) {
  let rows = rows_of(lane, group, groups);
  var part = vec2f(0.0);
  for (var block = lane % LANES; block < WIDTH; block += LANES) {
    let cells = rows * WIDTH + block;
    if (rows.x < ROWS) { part.x += scale_of(cells.x) * of_sums(cells.x, block); }
    if (rows.y < ROWS) { part.y += scale_of(cells.y) * of_sums(cells.y, block); }
  }
  leave(lane, rows, part);
}
