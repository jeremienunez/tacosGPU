// A row turned by the normalized Walsh-Hadamard matrix, block by block: sums and differences,
// then one scale. `fold` takes the signs first and gives what a ternary table receives.
// `unfold` takes them last and brings the row of a token back to the plain basis.
override FOLD: u32;
override SCALE: f32;

@group(0) @binding(0) var<storage, read> row: array<f32>;
@group(0) @binding(1) var<storage, read> signs: array<f32>;
@group(0) @binding(2) var<storage, read_write> turned: array<f32>;

const LANES = 256u;
var<workgroup> held: array<f32, FOLD>;

// One lane writes both values of a pair.
fn turn(lane: u32) {
  workgroupBarrier();
  for (var half = 1u; half < FOLD; half *= 2u) {
    for (var pair = lane; pair < FOLD / 2u; pair += LANES) {
      let low = pair + pair / half * half;
      let left = held[low];
      let right = held[low + half];
      held[low] = left + right;
      held[low + half] = left - right;
    }
    workgroupBarrier();
  }
}

@compute @workgroup_size(LANES)
fn fold(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let first = group.x * FOLD;
  for (var i = lane; i < FOLD; i += LANES) { held[i] = row[first + i] * signs[first + i]; }
  turn(lane);
  for (var i = lane; i < FOLD; i += LANES) { turned[first + i] = held[i] * SCALE; }
}

@compute @workgroup_size(LANES)
fn unfold(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
  let first = group.x * FOLD;
  for (var i = lane; i < FOLD; i += LANES) { held[i] = row[first + i]; }
  turn(lane);
  for (var i = lane; i < FOLD; i += LANES) { turned[first + i] = held[i] * SCALE * signs[first + i]; }
}
