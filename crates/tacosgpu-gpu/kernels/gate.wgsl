// The hidden row of the feed-forward: one half opens the other. The second axis of the groups is
// the rank of the token in a batch, zero for one token: its halves come after those of the first.
override VALUES: u32;

@group(0) @binding(0) var<storage, read_write> gates: array<f32>;
@group(0) @binding(1) var<storage, read> up: array<f32>;

// Past this exponent a 32-bit float is infinite.
const FARTHEST = 88.0;
const LANES = 128u;

@compute @workgroup_size(LANES)
fn gate(@builtin(global_invocation_id) id: vec3u) {
  if (id.x < VALUES) {
    let at = id.y * VALUES + id.x;
    let value = gates[at];
    gates[at] = (value / (1.0 + exp(min(-value, FARTHEST)))) * up[at];
  }
}
