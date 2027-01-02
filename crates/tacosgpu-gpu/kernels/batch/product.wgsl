// A ternary table multiplied by the activations of a batch, signed bytes that `pack_bytes` wrote.
// A unit of work is a packet of eight tokens and one row of the table: the unit divided by ROWS
// is the packet, the rest the row. A unit has SHARING lanes, each taking one block of 128 columns
// in as many, as `product` does: the sums are added in its order. The weights of a block are
// unpacked once for the eight tokens. Nothing is written for a token past the count, for the last
// packet may be part empty. A table with more groups than a card takes along one axis is spread
// over two.
override COLUMNS: u32;
override ROWS: u32;
// 1 when the result is added to the row that receives it.
override ADD: u32;
// The lanes that share one row of the table.
override SHARING: u32;
// The most tokens of a batch, which says where the bytes of each one are.
override BATCH: u32;

@group(0) @binding(0) var<storage, read> packed: array<vec4u>;
@group(0) @binding(1) var<storage, read> signs: array<vec4u>;
@group(0) @binding(2) var<storage, read> scales: array<u32>;
@group(0) @binding(3) var<storage, read_write> given: array<f32>;
// The tokens of the batch.
@group(0) @binding(4) var<storage, read> count: u32;

const LANES = 128u;
const BLOCK = 128u;
// The tokens of a packet.
const TOKENS = 8u;
// The rows of four words of a block of one token: its bytes, then its four scales.
const BYTES = 8u;
const PACKED = 9u;
// Four bits, each moved to the lowest bit of a byte of its own, then a whole byte.
const NIBBLE = 15u;
const SPREAD = 0x204081u;
const LOWEST = 0x01010101u;
const BYTE = 255u;
const PARTS = LANES * TOKENS;
var<workgroup> parts: array<f32, PARTS>;

fn scale_of(block: u32) -> f32 {
  return unpack2x16float(scales[block / 2u])[block % 2u];
}

// A one in the byte of each set bit of half a word of signs, sixteen columns.
fn spread(word: u32, half: u32) -> vec4u {
  let at = (vec4u(0u, 1u, 2u, 3u) + vec4u(4u * half)) * 4u;
  return (((vec4u(word) >> at) & vec4u(NIBBLE)) * SPREAD) & vec4u(LOWEST);
}

// The weights of one block of the table, a byte for each column: 1, -1, or 0 where the table has
// neither sign or both. They lie as the bytes of a block of a token do.
fn weights_of(cell: u32) -> array<vec4u, BYTES> {
  let plus = signs[2u * cell];
  let minus = signs[2u * cell + 1u];
  let up = plus & ~minus;
  let down = minus & ~plus;
  var weights: array<vec4u, BYTES>;
  for (var i = 0u; i < BYTES; i++) {
    weights[i] = spread(up[i / 2u], i % 2u) | (spread(down[i / 2u], i % 2u) * BYTE);
  }
  return weights;
}

// One block of the table against one block of a token, which starts at the row `at`: four whole
// sums, one for each 32 columns, each with the scale of its values.
fn block_of(cell: u32, weights: ptr<function, array<vec4u, BYTES>>, at: u32) -> f32 {
  var sums = vec4i(0);
  for (var i = 0u; i < BYTES; i++) {
    let weight = (*weights)[i];
    let value = packed[at + i];
    sums[i / 2u] += dot4I8Packed(weight.x, value.x) + dot4I8Packed(weight.y, value.y)
      + dot4I8Packed(weight.z, value.z) + dot4I8Packed(weight.w, value.w);
  }
  let four = vec4f(sums) * bitcast<vec4f>(packed[at + BYTES]);
  return (four.x + four.y + four.z + four.w) * scale_of(cell);
}

@compute @workgroup_size(LANES)
fn batch_product(@builtin(workgroup_id) group: vec3u, @builtin(num_workgroups) groups: vec3u,
                 @builtin(local_invocation_index) lane: u32) {
  let unit = (group.y * groups.x + group.x) * (LANES / SHARING) + lane / SHARING;
  let row = unit % ROWS;
  let first = unit / ROWS * TOKENS;
  let own = lane % SHARING;
  var part: array<f32, TOKENS>;
  if (first < count) {
    for (var block = own; block < COLUMNS / BLOCK; block += SHARING) {
      let cell = row * (COLUMNS / BLOCK) + block;
      var weights = weights_of(cell);
      for (var token = 0u; token < TOKENS; token++) {
        // A packet may reach past the batch: those tokens read its last one, and nothing of
        // theirs is written.
        let at = (block * BATCH + min(first + token, BATCH - 1u)) * PACKED;
        part[token] += block_of(cell, &weights, at);
      }
    }
  }
  for (var token = 0u; token < TOKENS; token++) { parts[lane * TOKENS + token] = part[token]; }
  workgroupBarrier();
  if (own == 0u) {
    for (var token = 0u; token < TOKENS; token++) {
      if (first + token < count) {
        var sum = 0.0;
        for (var i = 0u; i < SHARING; i++) { sum += parts[(lane + i) * TOKENS + token]; }
        let at = (first + token) * ROWS + row;
        if (ADD == 1u) { given[at] += sum; } else { given[at] = sum; }
      }
    }
  }
}
