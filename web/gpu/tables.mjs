// Device storage for the pinned model. All dimensions agree with resident.rs.
// Each table stores its sign words first, followed by its binary16 scales.
const stride = 18;
const layerGains = 4352 * 4;
const layerKV = 512 * 1024 * 2 * 4;

export function storage(device, wasm, layout) {
  const usage = GPUBufferUsage;
  const rw = usage.STORAGE | usage.COPY_DST;
  const maximum = wasm.gpu_bytes();
  let bytes = 0;
  let uploads = 0;
  function allocate(size, flags = rw) {
    bytes += size;
    if (bytes > maximum) throw Error("InsufficientMemory");
    return device.createBuffer({ size, usage: flags });
  }
  const state = allocate(wasm.gpu_arena(), rw | usage.COPY_SRC);
  const kv = allocate(28 * layerKV, usage.STORAGE);
  const gains = allocate(28 * layerGains + 8192);
  const turns = allocate(512 * 128 * 4);
  const readers = Array.from({ length: 2 }, () =>
    allocate(4 * (1 + wasm.gpu_batch()), usage.COPY_DST | usage.MAP_READ),
  );

  function install(ptr, gainPtr, rotationPtr) {
    const memory = wasm.memory.buffer;
    const offsets = new Uint32Array(memory, ptr, 197);
    device.queue.writeBuffer(gains, 0, memory, gainPtr, gains.size);
    device.queue.writeBuffer(turns, 0, memory, rotationPtr, turns.size);
    // Repack once, in fixed chunks of 32K Q1 blocks. Keep no host staging.
    const masks = new Uint16Array(32768 * 8);
    const scales = new Uint16Array(32768);
    function group(layer, lengths) {
      const blocks = lengths.reduce((n, size) => n + size, 0);
      const table = allocate(blocks * stride);
      let offset = 0;
      for (const n of lengths) {
        const src = new Uint16Array(memory, offsets[uploads++], n * 9);
        for (let b = 0; b < n; b += scales.length) {
          const count = Math.min(n - b, scales.length);
          for (let i = 0; i < count; i++) {
            const from = (b + i) * 9;
            scales[i] = src[from];
            for (let j = 0; j < 8; j++) masks[i * 8 + j] = src[from + 1 + j];
          }
          device.queue.writeBuffer(table, offset * 16, masks, 0, count * 8);
          device.queue.writeBuffer(table, blocks * 16 + offset * 2, scales, 0, count);
          offset += count;
        }
      }
      const entries = [
        { buffer: state },
        { buffer: table },
        { buffer: gains, offset: layer * layerGains, size: layer === 28 ? 8192 : layerGains },
        { buffer: turns },
        { buffer: kv, offset: (layer % 28) * layerKV, size: layerKV },
      ].map((resource, binding) => ({ resource, binding }));
      return device.createBindGroup({ layout, entries });
    }
    const layers = Array.from({ length: 28 }, (_, l) => [
      group(l, [32768, 16384, 16384]),
      group(l, [32768]),
      group(l, [98304, 98304]),
      group(l, [98304]),
    ]);
    const head = group(28, [151669 * 16]);
    if (uploads !== 197 || bytes !== maximum) throw Error("InvalidShape");
    return { layers, head };
  }
  return { state, readers, install, size: () => bytes };
}
