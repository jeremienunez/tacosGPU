// The row of a token, read from the ternary table of the tokens: each value is plus, zero or
// minus the scale of its block of 128. The second axis of the groups is the rank of the token in
// a batch, zero for one token: its word comes after the first one, and so does its row.
override WIDTH: u32;

@group(0) @binding(0) var<storage, read> tokens: array<u32>;
@group(0) @binding(1) var<storage, read> signs: array<u32>;
@group(0) @binding(2) var<storage, read> scales: array<u32>;
@group(0) @binding(3) var<storage, read_write> plain: array<f32>;

// The words before the tokens: the place of the token, a fault, the place after the piece of
// keys and values that receives it, the place where the submission starts.
const BEFORE = 4u;
const BLOCK = 128u;
// The values of one word of signs.
const WORD = 32u;
const LANES = 128u;

fn scale_of(block: u32) -> f32 {
  return unpack2x16float(scales[block / 2u])[block % 2u];
}

@compute @workgroup_size(LANES)
fn embedding(@builtin(global_invocation_id) id: vec3u) {
  let column = id.x;
  // By blocks: 32 bits do not always count the values of the table.
  let block = tokens[BEFORE + tokens[0] + id.y] * (WIDTH / BLOCK) + column / BLOCK;
  // Four words say which values are positive, then four which are negative.
  let word = 8u * block + column % BLOCK / WORD;
  let plus = (signs[word] >> (column % WORD)) & 1u;
  let minus = (signs[word + 4u] >> (column % WORD)) & 1u;
  plain[id.y * WIDTH + column] = (f32(plus) - f32(minus)) * scale_of(block);
}
