// Run in Chrome. Time only the first pass, without CPU waits or readback
// inside the timestamp interval. Repetitions reuse the same synthetic K/V.
export async function measure({ kernels, vendor, lengths, rounds }) {
  const adapter = await navigator.gpu.requestAdapter({powerPreference:"high-performance"});
  if (!adapter || adapter.info.isFallbackAdapter || adapter.info.vendor !== vendor ||
      !adapter.features.has("timestamp-query")) throw Error("Hardware timestamps unavailable");
  const device = await adapter.requestDevice({requiredFeatures:["timestamp-query"]});
  try {
    device.pushErrorScope("validation");
    device.pushErrorScope("out-of-memory");
    const buffer = (size, usage) => device.createBuffer({size, usage});
    const flags = GPUBufferUsage;
    const state = buffer(786432, flags.STORAGE | flags.COPY_DST);
    const cache = buffer(4194304, flags.STORAGE | flags.COPY_DST);
    const count = kernels.length * 2;
    const querySet = device.createQuerySet({type:"timestamp",count});
    const resolved = buffer(count*8, flags.QUERY_RESOLVE | flags.COPY_SRC);
    const staging = buffer(count*8, flags.COPY_DST | flags.MAP_READ);
    const q = Float32Array.from({length:2048}, (_,i) => 2 * Math.sin(i*0.13));
    device.queue.writeBuffer(state, (2+512+2048+6144)*4, q);
    const values = new Float32Array(1048576);
    for (let h=0;h<8;h++) for (let k=0;k<512;k++) for (let d=0;d<128;d++) {
      values[(k>>5)*32768+(k&31)+(h*128+d)*32] = Math.cos((k*13+h*17+d)*0.13);
      values[524288+h*65536+k*128+d] = Math.sin(k*0.17+h+d*0.19);
    }
    device.queue.writeBuffer(cache, 0, values);
    const ops = new Map();
    for (const {name,code,groups} of kernels) {
      const module = device.createShaderModule({code});
      const pipeline = await device.createComputePipelineAsync({
        layout:"auto", compute:{module,entryPoint:"attention"},
      });
      const bind = device.createBindGroup({layout:pipeline.getBindGroupLayout(0), entries:[
        {binding:0,resource:{buffer:state}}, {binding:4,resource:{buffer:cache}},
      ]});
      ops.set(name,{pipeline,bind,groups});
    }
    const samples = [];
    async function batch(order, length, repeats) {
      const enc = device.createCommandEncoder();
      for (const [i,name] of order.entries()) {
        const {pipeline,bind,groups} = ops.get(name);
        const pass = enc.beginComputePass({timestampWrites:{
          querySet, beginningOfPassWriteIndex:i*2, endOfPassWriteIndex:i*2+1,
        }});
        pass.setPipeline(pipeline);
        pass.setBindGroup(0,bind);
        for (let j=0;j<repeats;j++) pass.dispatchWorkgroups(groups,Math.ceil(length/32));
        pass.end();
      }
      enc.resolveQuerySet(querySet,0,count,resolved,0);
      enc.copyBufferToBuffer(resolved,0,staging,0,count*8);
      device.queue.submit([enc.finish()]);
      await staging.mapAsync(GPUMapMode.READ);
      const data = new BigUint64Array(staging.getMappedRange()).slice();
      staging.unmap();
      return order.map((name,i) => ({name,begin:String(data[i*2]),end:String(data[i*2+1])}));
    }
    for (const length of lengths) {
      device.queue.writeBuffer(state,0,Uint32Array.of(length-1,0));
      let repeats=128;
      await batch(rounds[0],length,repeats);
      // One common count per length. Coarse clocks need multi-ms batches.
      for (;;) {
        const trials = await batch(rounds[0],length,repeats);
        if (trials.every(t => BigInt(t.end)-BigInt(t.begin)>=4000000n)) break;
        if (repeats===8192) throw Error("Insufficient timestamp resolution");
        repeats*=2;
      }
      for (const order of rounds.slice(0,5)) await batch(order,length,repeats);
      for (const [round,order] of rounds.entries()) {
        const times = await batch(order,length,repeats);
        times.forEach((v,slot) => samples.push({length,repeats,round,slot,...v}));
      }
    }
    for (let i=0;i<2;i++) {
      const error = await device.popErrorScope();
      if (error) throw Error(error.message);
    }
    return samples;
  } finally {
    device.destroy();
  }
}
