// The causal convolution of a recurrent block: each channel keeps its last values, one fewer
// than it has taps, the oldest first.
override CHANNELS: u32;
override TAPS: u32;

@group(0) @binding(0) var<storage, read> row: array<f32>;
@group(0) @binding(1) var<storage, read> taps: array<f32>;
@group(0) @binding(2) var<storage, read_write> memory: array<f32>;
@group(0) @binding(3) var<storage, read_write> convolved: array<f32>;

// Past this exponent a 32-bit float is infinite.
const FARTHEST = 88.0;
const LANES = 128u;

@compute @workgroup_size(LANES)
fn convolution(@builtin(global_invocation_id) id: vec3u) {
  let channel = id.x;
  if (channel >= CHANNELS) { return; }
  let kept = TAPS - 1u;
  let first = channel * kept;
  let own = channel * TAPS;
  var sum = row[channel] * taps[own + kept];
  for (var i = 0u; i < kept; i++) { sum += memory[first + i] * taps[own + i]; }
  for (var i = 1u; i < kept; i++) { memory[first + i - 1u] = memory[first + i]; }
  if (kept > 0u) { memory[first + kept - 1u] = row[channel]; }
  convolved[channel] = sum / (1.0 + exp(min(-sum, FARTHEST)));
}
