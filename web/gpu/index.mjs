// Q1_0 projection of one validated tensor range. device.mjs handles WebGPU,
// q1.wgsl the kernel, and projection.wasm the plan, validation and CPU replay.
import { connect, deviceLimits, dispatch, GPUFailure } from "./device.mjs";

const MAX = 0xffffffff;
const align = bytes => Math.ceil(bytes / 4) * 4;

export class ProjectionError extends Error {
  constructor(code) {
    super(code);
    this.name = "ProjectionError";
    this.code = code;
  }
}

async function resource(name) {
  const response = await fetch(new URL(name, import.meta.url), { credentials: "omit" });
  if (!response.ok) throw new ProjectionError("RuntimeUnavailable");
  return response;
}

export async function loadProjection(gpu = globalThis.navigator?.gpu) {
  let wasm;
  try {
    const binary = await resource("projection.wasm");
    wasm = await WebAssembly.compile(await binary.arrayBuffer());
  } catch {
    throw new ProjectionError("RuntimeUnavailable");
  }
  let shader;
  if (gpu) {
    try {
      shader = await (await resource("q1.wgsl")).text();
    } catch {
      // The WASM path remains available without the optional kernel.
    }
  }
  return request => project(wasm, shader, gpu, request);
}

function tile(api, rows, input) {
  const stride = input.length / 128 * 18;
  const packedSize = align(rows * stride);
  const offset = api.reserve(rows, input.length) >>> 0;
  if (!offset) throw new ProjectionError("InsufficientMemory");
  const x = new Float32Array(api.memory.buffer, api.input() >>> 0, input.length);
  x.set(input);
  const packed = new Uint8Array(api.memory.buffer, offset, packedSize);
  return { rows, input: x, stride, packed, packedSize };
}

async function project(wasm, shader, gpu, { weights, input, rows, budgetBytes }) {
  if (!(input instanceof Float32Array) || !input.length || input.length > MAX || input.length % 128 ||
      !Number.isInteger(rows) || rows < 1 || rows > MAX ||
      !Number.isInteger(budgetBytes) || budgetBytes < 1 || budgetBytes > MAX) {
    throw new ProjectionError("InvalidShape");
  }
  const bytes = rows * (input.length / 128) * 18;
  if (!Number.isSafeInteger(bytes) || !(weights instanceof Blob) || weights.size !== bytes) {
    throw new ProjectionError("InvalidPayload");
  }
  if (!input.every(Number.isFinite)) throw new ProjectionError("InvalidInput");
  const cols = input.length;
  let api;
  try {
    api = new WebAssembly.Instance(wasm).exports;
  } catch {
    throw new ProjectionError("RuntimeUnavailable");
  }
  const plan = (binding, groups) => api.plan(rows, cols, binding, budgetBytes, groups) >>> 0;
  const cpuRows = plan(MAX, MAX);
  // Bound the caller-visible result separately by the same byte count.
  if (!cpuRows || rows * 4 > budgetBytes) throw new ProjectionError("InsufficientMemory");
  let copy, output;
  try {
    copy = new Float32Array(input);
    output = new Float32Array(rows);
  } catch {
    throw new ProjectionError("InsufficientMemory");
  }
  let device, fallback, batch;
  let gpuBytes = 0;
  async function run(submit) {
    const { rows: count, packed, stride } = batch;
    for (let first = 0; first < rows; first += count) {
      const n = Math.min(rows - first, count);
      const size = n * stride;
      let chunk;
      try {
        chunk = await weights.slice(first * stride, first * stride + size).arrayBuffer();
      } catch {
        throw new ProjectionError("ReadFailed");
      }
      if (chunk.byteLength !== size) throw new ProjectionError("InvalidPayload");
      packed.set(new Uint8Array(chunk));
      packed.fill(0, size, align(size));
      const result = api.process(n, submit ? 0 : 1) >>> 0;
      if (!result) throw new ProjectionError("InvalidProjection");
      const dst = output.subarray(first, first + n);
      if (submit) await submit(packed.subarray(0, align(size)), dst);
      else dst.set(new Float32Array(api.memory.buffer, result, n));
    }
    return { output, backend: submit ? "webgpu" : "wasm", fallback, tileRows: count, gpuBytes };
  }

  try {
    if (!shader) throw new GPUFailure("BackendUnavailable");
    // Prevent overflow in an F32 reduction even when large terms cancel.
    const safe = 1.7e38 / (65504 * cols);
    if (copy.some(x => Math.abs(x) > safe)) throw new GPUFailure("ScalarRequired");
    device = await connect(gpu);
    const count = plan(...deviceLimits(device));
    if (!count) throw new GPUFailure("DeviceLimits");
    batch = tile(api, count, copy);
    // Retain the requested footprint even for a failed GPU attempt.
    gpuBytes = batch.packedSize + copy.byteLength + count * 8;
    return await dispatch(device, shader, batch, run);
  } catch (e) {
    if (!(e instanceof GPUFailure)) throw e;
    fallback = e.message;
  } finally {
    device?.destroy();
  }
  // Start again at row zero on the same immutable Blob. No partial result
  // is observable, even when a later tile failed.
  batch ??= tile(api, cpuRows, copy);
  return run(null);
}
