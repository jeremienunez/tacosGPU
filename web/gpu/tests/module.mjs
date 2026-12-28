// Exercise the built WASM without any adapter or browser dependency.
import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

const dir = resolve(process.argv[2] ?? "artifacts/gpu");
const { loadProjection, ProjectionError } = await import(pathToFileURL(dir + "/index.mjs"));
globalThis.fetch = async url => new Response(await readFile(url));
const scalar = await loadProjection(null);

function table(count = 5) {
  const b = new Uint8Array(count * 18);
  for (let i = 0; i < count; i++) {
    b[i * 18 + 1] = 0x38;
    b[i * 18 + 2] = 129;
    b[i * 18 + 3] = 1;
    b[i * 18 + 17] = 128;
  }
  return b;
}
const sample = { rows: 5, input: new Float32Array(128).fill(1), weights: new Blob([table()]), budgetBytes: 592 };
const rejects = (code, override) =>
  assert.rejects(() => scalar({ ...sample, ...override }), e => e instanceof ProjectionError && e.code === code);

test("bounded reads, no full tensor copy and no caller mutation between tiles", async () => {
  const reads = [];
  class Source extends Blob {
    slice(start, end) {
      reads.push([start, end]);
      return super.slice(start, end);
    }
    arrayBuffer() {
      throw Error("entire tensor read");
    }
  }
  const input = sample.input.slice();
  const running = scalar({ ...sample, input, weights: new Source([table()]) });
  input.fill(0);
  const result = await running;
  assert.equal(result.backend, "wasm");
  assert.equal(result.fallback, "BackendUnavailable");
  assert.equal(result.tileRows, 3);
  assert.deepEqual(reads, [[0, 54], [54, 90]]);
  assert.deepEqual([...result.output], Array(5).fill(-60));
});

test("reject malformed dimensions, invalid input and bad lengths before staging", async () => {
  for (const n of [0, -1, 1.5, 2 ** 32, NaN, Infinity]) {
    await rejects("InvalidShape", { rows: n });
    await rejects("InvalidShape", { budgetBytes: n });
  }
  for (const n of [0, 1, 129]) await rejects("InvalidShape", { input: new Float32Array(n) });
  await rejects("InvalidShape", { input: new Float64Array(128) });
  await rejects("InvalidPayload", { weights: new Blob([table(4)]) });
  await rejects("InvalidPayload", { weights: new Blob([table(6)]) });
  for (const bad of [NaN, Infinity, -Infinity]) {
    const input = sample.input.slice();
    input[127] = bad;
    await rejects("InvalidInput", { input });
  }
  await rejects("InsufficientMemory", { budgetBytes: 539 });
  const result = await scalar({ ...sample, budgetBytes: 540 });
  assert.equal(result.tileRows, 1);
  assert.deepEqual([...result.output], Array(5).fill(-60));
});

test("scales are validated in the last tile, even after earlier success", async () => {
  for (const bad of [0x7c, 0x7e, 0xfc]) {
    const bytes = table();
    bytes[73] = bad;
    await rejects("InvalidProjection", { weights: new Blob([bytes]) });
  }
  const invalid = new Float32Array(128).fill(3.4e38);
  await rejects("InvalidProjection", { input: invalid });
});

test("device limits, refused adapter, explicit scalar replay for extreme input", async () => {
  const limits = {
    maxBufferSize: 4096, maxStorageBufferBindingSize: 4096,
    maxComputeWorkgroupSizeX: 64, maxComputeInvocationsPerWorkgroup: 64,
    maxComputeWorkgroupStorageSize: 256, maxStorageBuffersPerShaderStage: 3,
    maxComputeWorkgroupsPerDimension: 4,
  };
  for (const field of Object.keys(limits)) {
    let releases = 0;
    const project = await loadProjection({ requestAdapter: () => ({ requestDevice: () => ({
      limits: { ...limits, [field]: 0 }, destroy() { releases++; },
    }) }) });
    const result = await project(sample);
    assert.equal(result.fallback, "DeviceLimits");
    assert.deepEqual([...result.output], Array(5).fill(-60));
    assert.equal(releases, 1);
  }
  const refused = await loadProjection({ requestAdapter: () => Promise.reject(Error("refused")) });
  assert.equal((await refused(sample)).fallback, "BackendUnavailable");
  const input = new Float32Array(128);
  input[0] = 1e37;
  const replay = await refused({ ...sample, input });
  assert.equal(replay.fallback, "ScalarRequired");
  assert.equal(replay.output[0], Math.fround(input[0] * 0.5));
});

test("WASM rejects operations before reserve and oversized or zero tiles", async () => {
  const { instance } = await WebAssembly.instantiate(await readFile(dir + "/projection.wasm"));
  const api = instance.exports;
  assert.equal(api.input(), 0);
  assert.equal(api.process(1, true), 0);
  assert.equal(api.reserve(0,128), 0);
  assert.equal(api.reserve(1,127), 0);
  assert.notEqual(api.reserve(1,128), 0);
  assert.equal(api.reserve(1,128), 0);
  assert.equal(api.process(1, 2), 0);
  assert.equal(api.process(0, true), 0);
  assert.equal(api.process(2, false), 0);
});

test("failed and truncated tile reads never return partial output", async () => {
  class Broken extends Blob {
    slice(start, end) {
      if (start) throw Error("local read failed");
      return super.slice(start, end);
    }
  }
  class Short extends Blob {
    slice(start, end) {
      return super.slice(start, end - 1);
    }
  }
  await rejects("ReadFailed", { weights: new Broken([table()]) });
  await rejects("InvalidPayload", { weights: new Short([table()]) });
});

test("comparison preserves the short replay and selects only verified public input lengths", async () => {
  const { workload } = await import("./workload.mjs");
  const { createHash } = await import("node:crypto");
  const short = workload();
  assert.equal(short.input.length, 15);
  assert.equal(short.suffix, "");
  assert.equal(short.digest, "d6f46f8f28b04ec1a2182411c6926b472549b3971d2224483e340c8532a3b8b4");
  assert.deepEqual(workload("15"), short);
  const long = workload("128");
  assert.equal(long.input.length, 128);
  assert.ok(long.prompt.startsWith(short.prompt));
  assert.ok(long.prompt.endsWith("66, "));
  assert.notEqual(long.suffix, short.suffix);
  const hash = value => createHash("sha256").update(value).digest("hex");
  assert.equal(hash(long.prompt), "dd31a6370153809dd372b576bd7eefebe0b7ab0bf8c9ffb589cc4f9b96855405");
  assert.equal(hash(long.input.join(" ")), "7f4f92712037f2dc7d3ed5e3db0cfbf2143ac8031bfde9f345e2009d4e8e3400");
  assert.match(long.digest, /^[0-9a-f]{64}$/);
  const full = workload("384");
  assert.equal(full.input.length,384);
  assert.equal(full.suffix,"-384");
  assert.ok(full.prompt.startsWith(long.prompt));
  assert.equal(hash(full.prompt), "44e72d86bc6d7b14522912722cf99e58d9235f549ebf55ee7e12f72dc902725e");
  assert.equal(hash(full.input.join(" ")), "4bb61fd395a3a39d4dc31dbd33b706bfc3584120bcdbd78c077dd9d78abf80cb");
  assert.equal(full.digest,"783bd63e80a6058809cbc7015e85703efd92c9c297ae907decc825ab30b2b831");
  for (const bad of ["", "16", "128 ", "383", "385", "512", "128.0"]) assert.throws(() => workload(bad), /INPUT_TOKENS/);
});

test("every fused gate/up group has a valid pair of rows, including Xe-LPG", async t => {
  const { graph } = await import("../graph.mjs");
  globalThis.GPUShaderStage = { COMPUTE: 4 };
  t.after(() => { delete globalThis.GPUShaderStage; });
  for (const architecture of ["xe-lpg", "blackwell"]) {
    const device = {
      adapterInfo: { architecture },
      createBindGroupLayout() {},
      createPipelineLayout() {},
      createShaderModule() {},
      async createComputePipelineAsync({ compute }) { return compute; },
    };
    for (const integer of [true, false]) {
      const plan = await graph(device, "", integer);
      let constants, pairs = 0;
      const pass = {
        setBindGroup() {},
        setPipeline(kernel) { constants = kernel.constants; },
        dispatchWorkgroups(x, y) {
          if (constants?.MODE !== 3) return;
          if (y > 1) assert.equal(x, 256);
          pairs += x * y * (64 / constants.LANES);
        },
      };
      plan.record(pass, { layers: [[]] }, false, { blocks: 0, dispatches: 0 });
      assert.equal(pairs, 6144);
    }
  }
});
