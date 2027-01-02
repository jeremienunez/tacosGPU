// A ternary table multiplied by a row of 8-bit activations. SHARING lanes share a row of the
// table, and each takes one block of 128 columns in as many: a group computes 128 / SHARING rows.
// A table with more groups than a card takes along one axis is spread over two.
override COLUMNS: u32;
override ROWS: u32;
// 1 when the result is added to the row that receives it.
override ADD: u32;
// The lanes that share one row of the table.
override SHARING: u32;

@group(0) @binding(0) var<storage, read> packed: array<vec4u>;
@group(0) @binding(1) var<storage, read> signs: array<vec4u>;
@group(0) @binding(2) var<storage, read> scales: array<u32>;
@group(0) @binding(3) var<storage, read_write> given: array<f32>;

const LANES = 128u;
const BLOCK = 128u;
// The rows of a packed block: seven planes of magnitudes, the signs, the scales.
const MAGNITUDES = 7u;
const PACKED = 9u;
var<workgroup> parts: array<f32, LANES>;

fn scale_of(block: u32) -> f32 {
  return unpack2x16float(scales[block / 2u])[block % 2u];
}

// One block of the table against one block of the row: four whole sums, each with its scale.
fn block_of(cell: u32, block: u32) -> f32 {
  let plus = signs[2u * cell];
  let minus = signs[2u * cell + 1u];
  let negative = packed[block * PACKED + MAGNITUDES];
  let up = (plus & ~negative) | (minus & negative);
  let down = (minus & ~negative) | (plus & negative);
  var sums = vec4i(0);
  for (var bit = 0u; bit < MAGNITUDES; bit++) {
    let plane = packed[block * PACKED + bit];
    sums += (vec4i(countOneBits(up & plane)) - vec4i(countOneBits(down & plane))) << vec4u(bit);
  }
  let four = vec4f(sums) * bitcast<vec4f>(packed[block * PACKED + MAGNITUDES + 1u]);
  return (four.x + four.y + four.z + four.w) * scale_of(cell);
}

@compute @workgroup_size(LANES)
fn product(@builtin(workgroup_id) group: vec3u, @builtin(num_workgroups) groups: vec3u,
           @builtin(local_invocation_index) lane: u32) {
  let row = (group.y * groups.x + group.x) * (LANES / SHARING) + lane / SHARING;
  let own = lane % SHARING;
  var part = 0.0;
  if (row < ROWS) {
    for (var block = own; block < COLUMNS / BLOCK; block += SHARING) {
      part += block_of(row * (COLUMNS / BLOCK) + block, block);
    }
  }
  parts[lane] = part;
  workgroupBarrier();
  if (own == 0u && row < ROWS) {
    var sum = 0.0;
    for (var i = 0u; i < SHARING; i++) { sum += parts[lane + i]; }
    if (ADD == 1u) { given[row] += sum; } else { given[row] = sum; }
  }
}
