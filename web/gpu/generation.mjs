// Private to the generation worker. graph.mjs records device-only steps,
// tables.mjs budgets resident storage, state.wgsl and products.wgsl do the math.
import { connect, deviceLimits, GPUFailure } from "./device.mjs";
import { storage } from "./tables.mjs";
import { graph } from "./graph.mjs";

async function resource(name) {
  const response = await fetch(new URL(name, import.meta.url), { credentials: "omit" });
  if (!response.ok) throw new GPUFailure("BackendUnavailable");
  return response;
}

export async function prepare(env, budget, precision, context) {
  if (!WebAssembly.Suspending || !WebAssembly.promising) throw new GPUFailure("NoJSPI");
  let runtime, resume, complete, fail, address;
  const next = new WebAssembly.Suspending((...args) => runtime.next(...args));
  const request = new WebAssembly.Suspending(async (ptr, status, weights, gains, turns) => {
    if (!address) await runtime.install(weights >>> 0, gains >>> 0, turns >>> 0);
    address = ptr >>> 0;
    return new Promise((resolve) => {
      resume = resolve;
      complete(status);
    });
  });
  const module = await (await resource("../webgpu.wasm")).arrayBuffer();
  const { instance } = await WebAssembly.instantiate(module, { env: { ...env, next, request } });
  const wasm = instance.exports;
  // The kernels hold one context: another is refused before the device is asked for. Without
  // one, the worker asks again once it has read the length that the file declares.
  if (context !== undefined && wasm.choose_context(context) !== 0) throw new GPUFailure("UnsupportedContext");
  if (budget < wasm.gpu_bytes()) throw new GPUFailure("InsufficientMemory");
  const serve = WebAssembly.promising(wasm.serve);
  const wait = () =>
    new Promise((ok, reject) => {
      complete = ok;
      fail = reject;
    });
  const device = await connect(self.navigator.gpu);
  try {
    const [binding, groups] = deviceLimits(device);
    const l = device.limits;
    if (
      !wasm.gpu_plan(binding, groups, budget) ||
      l.maxStorageBuffersPerShaderStage < 5 ||
      l.maxBufferSize < 117440512 ||
      l.maxComputeInvocationsPerWorkgroup < 128 ||
      l.maxComputeWorkgroupSizeX < 128 ||
      l.maxComputeWorkgroupStorageSize < 4096
    ) {
      throw new GPUFailure("DeviceLimits");
    }
    const code = (
      await Promise.all(["state", "products"].map(async (n) => (await resource(n + ".wgsl")).text()))
    ).join("\n");
    runtime = await resident(device, code, wasm, precision);
    return {
      wasm,
      dispose: () => device.destroy(),
      // Enter WASM once. The tokenizer and checked model outlive every
      // request, then disappear with the worker. Never re-enter a suspension.
      start() {
        const ready = wait();
        serve().then(
          () => fail(new GPUFailure("InvalidModel")),
          (e) => fail(e),
        );
        return ready;
      },
      async generate(input, limit, chat) {
        runtime.reset();
        const done = wait();
        new Uint8Array(wasm.memory.buffer, address, input.length).set(input);
        // The top bit marks message records. See crates/tacosgpu-web/src/device.rs.
        resume(((chat ? 1 << 31 : 0) | (limit << 17) | input.length) >>> 0);
        const status = await done;
        await runtime.drain();
        return { status, gpu: runtime.report() };
      },
    };
  } catch (e) {
    device.destroy();
    throw e;
  }
}

async function resident(device, code, wasm, precision) {
  let lost = false;
  device.lost.then(() => {
    lost = true;
  });
  async function checked(action) {
    if (lost) throw new GPUFailure("DeviceLost");
    for (const scope of ["internal", "out-of-memory", "validation"]) device.pushErrorScope(scope);
    let operation;
    try {
      operation = action();
    } catch (e) {
      operation = Promise.reject(e);
    }
    const [result, ...errors] = await Promise.allSettled([
      operation,
      device.popErrorScope(),
      device.popErrorScope(),
      device.popErrorScope(),
    ]);
    if (lost) throw new GPUFailure("DeviceLost");
    if (result.status === "rejected" || errors.some((e) => e.status === "rejected" || e.value)) {
      throw new GPUFailure("GPUError");
    }
    return result.value;
  }
  const ops = await checked(() => graph(device, code, precision === "int8"));
  const memory = await checked(() => storage(device, wasm, ops.layout));
  const { state, readers } = memory;
  const batch = wasm.gpu_batch();
  let tables, stats, scheduled, index;
  const flights = [];
  function encode(count, input, start, reader) {
    const encoder = device.createCommandEncoder();
    const pass = encoder.beginComputePass();
    for (let i = 0; i < count; i++) ops.record(pass, tables, !!reader, stats);
    pass.end();
    if (reader) {
      encoder.copyBufferToBuffer(state, 4, reader, 0, 4);
      encoder.copyBufferToBuffer(state, 8 + 4 * (input + start), reader, 4, 4 * count);
    }
    device.queue.submit([encoder.finish()]);
    stats.submissions++;
  }
  function queue(input, limit, depth) {
    while (scheduled < limit && flights.length < depth) {
      const start = scheduled;
      const n = start === 0 ? 1 : Math.min(batch, limit - start);
      const reader = readers[index++ % readers.length];
      scheduled += n;
      const operation = checked(async () => {
        encode(n, input, start, reader);
        await reader.mapAsync(GPUMapMode.READ, 0, 4 * (n + 1));
        try {
          const words = new Uint32Array(reader.getMappedRange(0, 4 * (n + 1)));
          if (words[0] !== 0) throw new GPUFailure("GPUError");
          return words.slice(1);
        } finally {
          reader.unmap();
        }
      });
      // Observe rejection immediately even for a speculative batch.
      flights.push(
        operation.then(
          (value) => ({ value }),
          (error) => ({ error }),
        ),
      );
      stats.readbacks++;
    }
  }
  return {
    async install(weights, gains, turns) {
      tables = await checked(() => memory.install(weights, gains, turns));
      await device.queue.onSubmittedWorkDone();
      if (lost) throw new GPUFailure("DeviceLost");
    },
    reset() {
      scheduled = index = 0;
      stats = { blocks: 0, heads: 0, dispatches: 0, uploads: 0, submissions: 0, readbacks: 0 };
    },
    report() {
      return { ...stats, precision, gpuBytes: memory.size(), tables: tables ? 197 : 0, batch };
    },
    async drain() {
      for (const pending of flights.splice(0)) {
        const { error } = await pending;
        if (error) throw error;
      }
    },
    async next(ids, input, limit, done, result) {
      if (done === 0) {
        // Replacing the cursor hides all previous keys and token IDs. Queued prompt work is bounded.
        const window = batch * 4;
        for (let base = 0; base < Math.max(input - 1, 1); base += window) {
          if (base) await device.queue.onSubmittedWorkDone();
          await checked(() => {
            if (!base) {
              device.queue.writeBuffer(state, 0, new Uint32Array(2));
              device.queue.writeBuffer(state, 8, wasm.memory.buffer, ids >>> 0, input * 4);
            }
            const end = Math.min(base + window, input - 1);
            for (let pos = base; pos < end; pos += batch)
              encode(Math.min(batch, end - pos), 0, 0, null);
          });
        }
      }
      queue(input, limit, done === 0 ? 1 : 2);
      const { value, error } = await flights.shift();
      if (error) throw error;
      new Uint32Array(wasm.memory.buffer, result >>> 0, value.length).set(value);
      return value.length;
    },
  };
}
