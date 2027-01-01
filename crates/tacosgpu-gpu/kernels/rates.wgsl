// What a head of a recurrent block keeps of its memory, and how much of the token it writes
// there. One group computes both for one head, from the row of the token. The second axis of the
// groups is the rank of the token in a batch, zero for one token: its row and its shares come
// after those of the first one.
override WIDTH: u32;

@group(0) @binding(0) var<storage, read> row: array<vec4f>;
@group(0) @binding(1) var<storage, read> keep: array<vec4f>;
@group(0) @binding(2) var<storage, read> write: array<vec4f>;
@group(0) @binding(3) var<storage, read> speed: array<f32>;
@group(0) @binding(4) var<storage, read> shift: array<f32>;
// For each head: the share that is kept, then the share that is written.
@group(0) @binding(5) var<storage, read_write> shares: array<vec2f>;

const LANES = 64u;
// Past this exponent a 32-bit float is infinite.
const FARTHEST = 88.0;
var<workgroup> lanes: array<vec2f, LANES>;

@compute @workgroup_size(LANES)
fn rates(@builtin(workgroup_id) group: vec3u, @builtin(num_workgroups) groups: vec3u,
         @builtin(local_invocation_index) lane: u32) {
  let head = group.x;
  let first = group.y * (WIDTH / 4u);
  var sums = vec2f(0.0);
  for (var i = lane; i < WIDTH / 4u; i += LANES) {
    let at = head * (WIDTH / 4u) + i;
    sums += vec2f(dot(row[first + i], keep[at]), dot(row[first + i], write[at]));
  }
  lanes[lane] = sums;
  workgroupBarrier();
  for (var half = LANES / 2u; half > 0u; half >>= 1u) {
    if (lane < half) { lanes[lane] = lanes[lane] + lanes[lane + half]; }
    workgroupBarrier();
  }
  if (lane == 0u) {
    let value = lanes[0].x + shift[head];
    // The logarithm of 1 + exp(value), written so that no exponential grows.
    let slowed = max(value, 0.0) + log(1.0 + exp(-abs(value)));
    shares[group.y * groups.x + head] = vec2f(exp(speed[head] * slowed), 1.0 / (1.0 + exp(min(-lanes[0].y, FARTHEST))));
  }
}
