// Each dispatch reads back before the next tile can reuse these four buffers.
// A dedicated device keeps asynchronous error scopes private to this operation.
export class GPUFailure extends Error {}

export async function connect(gpu) {
  try {
    const adapter = await gpu?.requestAdapter({ powerPreference: "high-performance" });
    if (adapter) return await adapter.requestDevice();
  } catch {
    // Adapter creation is optional.
  }
  throw new GPUFailure("BackendUnavailable");
}

export function deviceLimits(device) {
  const limits = device.limits;
  if (limits.maxComputeWorkgroupSizeX < 64 || limits.maxComputeInvocationsPerWorkgroup < 64 ||
      limits.maxComputeWorkgroupStorageSize < 256 || limits.maxStorageBuffersPerShaderStage < 3) {
    throw new GPUFailure("DeviceLimits");
  }
  return [
    Math.min(limits.maxBufferSize, limits.maxStorageBufferBindingSize, 0xffffffff),
    limits.maxComputeWorkgroupsPerDimension,
  ];
}

export async function dispatch(device, shader, { rows, packedSize, input }, run) {
  const buffers = [];
  let lost = false;
  device.lost.then(() => { lost = true; });
  const allocate = (size, usage) => {
    const buffer = device.createBuffer({ size, usage });
    buffers.push(buffer);
    return buffer;
  };
  // Resolve validation and allocation errors before accepting any result.
  const scoped = async action => {
    device.pushErrorScope("internal");
    device.pushErrorScope("out-of-memory");
    device.pushErrorScope("validation");
    let result, error;
    try {
      result = await action();
    } catch (e) {
      error = e;
    }
    for (let i = 0; i < 3; i++) {
      const problem = await device.popErrorScope().catch(e => e);
      if (problem) error = problem;
    }
    if (lost) throw new GPUFailure("DeviceLost");
    if (error) throw new GPUFailure("GPUError", { cause: error });
    return result;
  };

  try {
    const { pipeline, group, packed, y, readback } = await scoped(async () => {
      const module = device.createShaderModule({ code: shader });
      const pipeline = await device.createComputePipelineAsync({
        layout: "auto", compute: { module, entryPoint: "project" },
      });
      const usage = GPUBufferUsage;
      const packed = allocate(packedSize, usage.STORAGE | usage.COPY_DST);
      const x = allocate(input.byteLength, usage.STORAGE | usage.COPY_DST);
      const y = allocate(rows * 4, usage.STORAGE | usage.COPY_SRC);
      const readback = allocate(rows * 4, usage.MAP_READ | usage.COPY_DST);
      const group = device.createBindGroup({
        layout: pipeline.getBindGroupLayout(0),
        entries: [packed, x, y].map((buffer, binding) => ({ binding, resource: { buffer } })),
      });
      device.queue.writeBuffer(x, 0, input);
      return { pipeline, group, packed, y, readback };
    });

    return await run((payload, dst) => scoped(async () => {
      if (lost) throw new GPUFailure("DeviceLost");
      device.queue.writeBuffer(packed, 0, payload);
      const encoder = device.createCommandEncoder();
      const pass = encoder.beginComputePass();
      pass.setPipeline(pipeline);
      pass.setBindGroup(0, group);
      pass.dispatchWorkgroups(dst.length);
      pass.end();
      encoder.copyBufferToBuffer(y, 0, readback, 0, dst.byteLength);
      device.queue.submit([encoder.finish()]);
      await readback.mapAsync(GPUMapMode.READ, 0, dst.byteLength);
      try {
        dst.set(new Float32Array(readback.getMappedRange(0, dst.byteLength)));
      } finally {
        readback.unmap();
      }
      if (!dst.every(Number.isFinite)) throw new GPUFailure("NonFiniteOutput");
    }));
  } finally {
    for (const buffer of buffers) buffer.destroy();
  }
}
