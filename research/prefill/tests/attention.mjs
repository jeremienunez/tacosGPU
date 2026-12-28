// Independent F64 reference on the same F32 input. Allocate test-only
// buffers on a separate device, outside all model measurements.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { between, specialize } from "../prompt.mjs";
import { attentionSource } from "../variants.mjs";

export async function checkAttention(page, shared = false, trial = null) {
  const read = file => readFileSync(new URL(file, import.meta.url), "utf8");
  const source = read("../../../web/gpu/state.wgsl");
  const old = between(source, "var<workgroup> scores", "var<workgroup> indices");
  const body = trial?.source ?? attentionSource(name => read("../" + name), shared, false);
  const groups = trial?.groups ?? (shared ? 8 : 16);
  const code = specialize(source, old, body);
  const result = await page.evaluate(async ({code, groups}) => {
    const adapter = await navigator.gpu.requestAdapter({ powerPreference: "high-performance" });
    if (adapter.info.isFallbackAdapter) throw Error("hardware required");
    const device = await adapter.requestDevice();
    const gpu = GPUBufferUsage;
    const rw = gpu.COPY_DST | gpu.STORAGE;
    const make = (size, usage) => device.createBuffer({size, usage});
    try {
      device.pushErrorScope("validation");
      const state = make(786432, rw | gpu.COPY_SRC);
      const cache = make(4194304, rw);
      const copy = make(2048 * 4, gpu.COPY_DST | gpu.MAP_READ);
      const module = device.createShaderModule({code});
      const pipelines = await Promise.all(["attention","combine"].map(async entryPoint => {
        const pipeline = await device.createComputePipelineAsync({layout:"auto", compute:{module,entryPoint}});
        const entries = [{binding:0,resource:{buffer:state}}];
        if (entryPoint === "attention") entries.push({binding:4,resource:{buffer:cache}});
        const group = device.createBindGroup({layout:pipeline.getBindGroupLayout(0), entries});
        return {pipeline,group};
      }));
      const query = Float32Array.from({length:2048}, (_,i) => 2 * Math.sin(i * 0.13));
      const kv = new Float32Array(1048576);
      const key = (h,k,d) => (k >> 5)*32768 + (k & 31) + (h*128+d)*32;
      const val = (h,k,d) => 524288 + h*65536 + k*128 + d;
      const x = (2+512+2048)*4;
      device.queue.writeBuffer(state,x+6144*4,query);
      let worst = 0;
      for (const n of [512,1,2,15,31,32,33,127,128,129,255,256,257,288,320,352,384,416,448,480,511]) {
        // Poison every invisible value. A stale tail would dominate the sum.
        kv.fill(1e6);
        for (let h=0;h<8;h++) for (let k=0;k<n;k++) for (let d=0;d<128;d++) {
          kv[key(h,k,d)] = Math.cos((k*13+h*17+d)*0.13);
          kv[val(h,k,d)] = Math.sin(k*0.17+h+d*0.19);
        }
        device.queue.writeBuffer(state,0,Uint32Array.of(n-1));
        device.queue.writeBuffer(cache,0,kv);
        const encoder = device.createCommandEncoder();
        const pass = encoder.beginComputePass();
        for (const [i,{pipeline,group}] of pipelines.entries()) {
          pass.setPipeline(pipeline);
          pass.setBindGroup(0,group);
          pass.dispatchWorkgroups(i ? 16 : groups,i ? 1 : Math.ceil(n/32));
        }
        pass.end();
        encoder.copyBufferToBuffer(state,x,copy,0,copy.size);
        device.queue.submit([encoder.finish()]);
        await copy.mapAsync(GPUMapMode.READ);
        const values = new Float32Array(copy.getMappedRange());
        for (let h=0;h<16;h++) {
          const g = h >> 1;
          const scores = Array.from({length:n}, (_,k) => {
            let dot=0;
            for (let i=0;i<128;i++) dot+=query[h*128+i]*kv[key(g,k,i)];
            return dot/Math.sqrt(128);
          });
          const peak = Math.max(...scores);
          const weights = scores.map(s => Math.exp(s-peak));
          const den = weights.reduce((s,w) => s+w);
          for (let i=0;i<128;i++) {
            let sum=0;
            for (let k=0;k<n;k++) sum+=weights[k]*kv[val(g,k,i)];
            worst=Math.max(worst,Math.abs(sum/den-values[h*128+i]));
          }
        }
        copy.unmap();
      }
      const error = await device.popErrorScope();
      if (error) throw Error(error.message);
      return {vendor:adapter.info.vendor, worst};
    } finally {
      device.destroy();
    }
  }, {code, groups});
  console.log(trial?.name ?? (shared ? "shared" : "original"), "versus F64", result);
  assert.ok(Number.isFinite(result.worst) && result.worst < 1e-5);
  return result;
}
