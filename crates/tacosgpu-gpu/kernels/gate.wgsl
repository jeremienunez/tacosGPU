// The hidden row of the feed-forward: one half opens the other.
override VALUES: u32;

@group(0) @binding(0) var<storage, read_write> gates: array<f32>;
@group(0) @binding(1) var<storage, read> up: array<f32>;

// Past this exponent a 32-bit float is infinite.
const FARTHEST = 88.0;
const LANES = 128u;

@compute @workgroup_size(LANES)
fn gate(@builtin(global_invocation_id) id: vec3u) {
  if (id.x < VALUES) {
    let value = gates[id.x];
    gates[id.x] = (value / (1.0 + exp(min(-value, FARTHEST)))) * up[id.x];
  }
}
