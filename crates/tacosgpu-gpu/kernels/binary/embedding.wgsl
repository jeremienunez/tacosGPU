// The row of a token, read from the binary table of the tokens: each value is plus or minus the
// scale of its block of 128.
override WIDTH: u32;
override VOCABULARY: u32;

@group(0) @binding(0) var<storage, read> tokens: array<u32>;
// Four words of signs for each block of the table, then the scales, two in a word.
@group(0) @binding(1) var<storage, read> table: array<vec4u>;
@group(0) @binding(2) var<storage, read_write> plain: array<f32>;

// The words before the tokens: the place of the token, a fault, the place after the piece of
// keys and values that receives it, the place where the submission starts.
const BEFORE = 4u;
const BLOCK = 128u;
// The values of one word of signs.
const WORD = 32u;
const LANES = 64u;

fn scale_of(block: u32) -> f32 {
  let word = table[VOCABULARY * (WIDTH / BLOCK) + block / 8u][block / 2u % 4u];
  return unpack2x16float(word)[block % 2u];
}

@compute @workgroup_size(LANES)
fn embedding(@builtin(global_invocation_id) id: vec3u) {
  let column = id.x;
  let block = tokens[BEFORE + tokens[0]] * (WIDTH / BLOCK) + column / BLOCK;
  let sign = (table[block][column / WORD % 4u] >> (column % WORD)) & 1u;
  let scale = scale_of(block);
  plain[column] = select(-scale, scale, sign == 1u);
}
