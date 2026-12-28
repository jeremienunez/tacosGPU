// Feed identical stripe results to both decode paths. The original combine
// writes an F32 row and quantize consumes it. The fused path must skip x.
import { readFileSync } from "node:fs";
import { between, specialize } from "../prompt.mjs";
import { attentionSource } from "../variants.mjs";

export async function checkPacking(page) {
  const read = file => readFileSync(new URL(file, import.meta.url), "utf8");
  const state = read("../../../web/gpu/state.wgsl");
  const products = read("../../../web/gpu/products.wgsl");
  const stripes = read("../stripes.wgsl");
  const pack = attentionSource(name => read("../" + name), false, true);
  const old = between(state, "var<workgroup> scores", "var<workgroup> indices");
  const source = kernel => specialize(state, old, kernel) + "\n" + products;
  const code = [source(stripes), source(pack)];
  const result = await page.evaluate(async ([original, fused]) => {
    const adapter = await navigator.gpu.requestAdapter({powerPreference:"high-performance"});
    if (!adapter || adapter.info.isFallbackAdapter) throw Error("hardware required");
    const device = await adapter.requestDevice();
    try {
      device.pushErrorScope("validation");
      // Offsets are 32-bit words. State.packed aligns to 16 bytes.
      const x = 2 + 512 + 2048;
      const packed = Math.ceil((x + 6144 + 4096) / 4) * 4;
      const stride = 40; // sign, seven planes, scale and total are vec4s
      const end = packed + 48 * stride;
      const logits = end + 12288;
      const gpu = GPUBufferUsage;
      const buffer = device.createBuffer({size:786432, usage:gpu.STORAGE | gpu.COPY_DST | gpu.COPY_SRC});
      const copy = device.createBuffer({size:end*4, usage:gpu.COPY_DST | gpu.MAP_READ});
      const module = device.createShaderModule({code:original});
      async function operation(module, entryPoint, groups) {
        const pipeline = await device.createComputePipelineAsync({layout:"auto", compute:{module,entryPoint}});
        const group = device.createBindGroup({layout:pipeline.getBindGroupLayout(0),
          entries:[{binding:0,resource:{buffer}}]});
        return pass => {
          pass.setPipeline(pipeline);
          pass.setBindGroup(0,group);
          pass.dispatchWorkgroups(groups);
        };
      }
      const baseline = [await operation(module,"combine",16), await operation(module,"quantize",8)];
      const candidate = [await operation(device.createShaderModule({code:fused}),"combine",16)];
      const input = new Uint32Array(logits + 16 * 16 * 130);
      const tiles = new Float32Array(input.buffer,logits*4);
      async function run(ops, sentinel) {
        input.fill(sentinel,x,end);
        device.queue.writeBuffer(buffer,0,input);
        const encoder = device.createCommandEncoder();
        const pass = encoder.beginComputePass();
        for (const op of ops) op(pass);
        pass.end();
        encoder.copyBufferToBuffer(buffer,0,copy,0,copy.size);
        device.queue.submit([encoder.finish()]);
        await copy.mapAsync(GPUMapMode.READ);
        const words = new Uint32Array(copy.getMappedRange().slice(0));
        copy.unmap();
        return words;
      }
      const lengths = [1,31,32,33,64,65,127,128,129,255,256,257,511,512];
      for (const n of lengths) {
        input[0] = n-1;
        tiles.fill(1e6); // invisible stripes
        for (let h=0;h<16;h++) for (let t=0;t<Math.ceil(n/32);t++) {
          const b = (h*16+t)*130;
          tiles[b+128] = h ? ((h*11+t*7)%23)*0.25 : 0;
          tiles[b+129] = h ? 1+(h+t)%Math.min(32,n-t*32) : 1;
          for (let i=0;i<128;i++) tiles[b+i] = Math.sin(i*0.19+t*0.37+h)*(t+1);
          if (!h) {
            // Zero, tiny negative values, ties and both sign extremes.
            tiles.fill(0,b,b+32);
            tiles.fill(-1e-32,b+32,b+64);
            for (let i=64;i<128;i++) tiles[b+i] = i-95.5;
            tiles[b+64] = -127;
            tiles[b+127] = 127;
          }
        }
        const ref = await run(baseline,0x55555555);
        const got = await run(candidate,0xaaaaaaaa);
        if (ref[1] || got[1]) throw Error("Unexpected bad flag at length " + n);
        for (let j=0;j<16*stride;j++) {
          if (got[packed+j] !== ref[packed+j]) throw Error("Packed word " + j + " differs at length " + n);
        }
        if (got.subarray(x,packed).some(u => u !== 0xaaaaaaaa) ||
            got.subarray(packed+16*stride).some(u => u !== 0xaaaaaaaa)) {
          throw Error("Unexpected scratch or packed tail write at length " + n);
        }
        // Decode the masks independently. Allow half a quantization step,
        // F32 rounding and the tiny-magnitude floor in quantize.
        const row = new Float32Array(ref.buffer,x*4,2048);
        const floats = new Float32Array(got.buffer);
        for (let j=0;j<2048;j++) {
          const slot = packed + (j >> 7)*stride + ((j >> 5)&3);
          const bit = j & 31;
          const sign = (got[slot] >>> bit)&1;
          let magnitude = 0;
          for (let k=0;k<7;k++) magnitude |= ((got[slot+4*(k+1)] >>> bit)&1) << k;
          const scale = floats[slot+32];
          const value = (sign ? -magnitude : magnitude)*scale;
          if (sign !== Number(row[j]<0) || !(Math.abs(value-row[j]) <= 0.5001*scale+1e-30)) {
            throw Error("F32 mismatch at length " + n + ", activation " + j);
          }
        }
      }
      // A finite F32 value above the rejection threshold triggers the
      // existing error path without depending on driver NaN behavior.
      input[0] = 0;
      tiles[15*16*130+127] = 3.402e38;
      tiles[15*16*130+129] = 1;
      for (const ops of [baseline,candidate]) {
        if ((await run(ops,0))[1] !== 1) throw Error("Missing range error");
      }
      const error = await device.popErrorScope();
      if (error) throw Error(error.message);
      return {vendor:adapter.info.vendor, fallback:adapter.info.isFallbackAdapter,
        lengths:lengths.length, words:lengths.length*16*stride, activations:lengths.length*2048};
    } finally {
      device.destroy();
    }
  }, code);
  console.log("Fused packing versus combine + quantize and F32",result);
}
