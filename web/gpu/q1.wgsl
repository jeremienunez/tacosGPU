// Q1_0: 128 weights per 18-byte block. One workgroup owns an output row.
@group(0) @binding(0) var<storage, read> packed: array<u32>;
@group(0) @binding(1) var<storage, read> inputRow: array<f32>;
@group(0) @binding(2) var<storage, read_write> outputRow: array<f32>;
var<workgroup> partial: array<f32, 64>;

fn weight(first: u32, column: u32) -> f32 {
    // Every scale starts on an even byte. Select either half of its word.
    let bits = (packed[first >> 2u] >> ((first & 2u) * 8u)) & 65535u;
    let exponent = (bits >> 10u) & 31u;
    let fraction = bits & 1023u;
    let normal = bitcast<f32>(((exponent + 112u) << 23u) | (fraction << 13u));
    let magnitude = select(normal, f32(fraction) * 0x1p-24f, exponent == 0u);
    let offset = first + 2u + (column >> 3u);
    let bit = ((offset & 3u) << 3u) + (column & 7u);
    let positive = ((packed[offset >> 2u] >> bit) & 1u) != 0u;
    return select(-magnitude, magnitude, positive != ((bits & 32768u) != 0u));
}

@compute @workgroup_size(64)
fn project(@builtin(workgroup_id) group: vec3<u32>,
           @builtin(local_invocation_index) lane: u32) {
    let count = arrayLength(&inputRow) / 128u;
    var sum = 0.0f;
    for (var b = 0u; b < count; b++) {
        let start = (group.x * count + b) * 18u;
        let x = 128u * b + lane;
        sum += weight(start, lane) * inputRow[x];
        sum += weight(start, lane + 64u) * inputRow[x + 64u];
    }
    partial[lane] = sum;
    for (var half = 32u; half > 0u; half >>= 1u) {
        workgroupBarrier();
        if (lane < half) {
            partial[lane] += partial[lane + half];
        }
    }
    if (lane == 0u) {
        outputRow[group.x] = partial[0];
    }
}
