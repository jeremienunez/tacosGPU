// PTQ1_0 streaming adapter. A tile is owned by one synchronous worker.
// Each sink receives a fresh copy. No WASM view survives the next call.
const BLOCK = 28, N = 8192;

export async function makeLoader(wasm) {
  const {instance} = await WebAssembly.instantiate(wasm, {});
  const {reserve, unpack, memory} = instance.exports;
  const start = reserve();
  const tile = new Uint8Array(memory.buffer, start, N*BLOCK);
  const planes = new Uint8Array(memory.buffer, start + N*BLOCK, N*32);
  const scales = new Uint8Array(memory.buffer, start + N*60, N*2);
  const stats = {blocks:0, tensors:0, timeMs:0, scratchBytes:N*62, wasmBytes:memory.buffer.byteLength};
  let active = false;
  function split(sendPlanes, sendScales, bytes) {
    if (!Number.isSafeInteger(bytes) || bytes<=0 || bytes%BLOCK) throw Error("PTQ1_0 size");
    const carry = new Uint8Array(BLOCK);
    let used=0, left=bytes, done=false;
    function write(count) {
      const t=performance.now();
      if (!unpack(count)) throw Error("Invalid PTQ1_0 scale");
      stats.timeMs+=performance.now()-t;
      stats.blocks+=count;
      sendPlanes(planes.slice(0,32*count));
      sendScales(scales.slice(0,2*count));
    }
    function push(chunk) {
      if (done || active || !(chunk instanceof Uint8Array) || chunk.length>left) {
        throw Error("Unexpected PTQ1_0 input");
      }
      active=true;
      try {
        left-=chunk.length;
        let pos=0;
        if (used) {
          const n=Math.min(chunk.length,BLOCK-used);
          carry.set(chunk.subarray(0,n),used);
          used+=n; pos=n;
          if (used!==BLOCK) return;
          tile.set(carry);
          write(1);
          used=0;
        }
        while (pos+BLOCK<=chunk.length) {
          const count=Math.min(N,Math.floor((chunk.length-pos)/BLOCK));
          tile.set(chunk.subarray(pos,pos+count*BLOCK));
          write(count);
          pos+=count*BLOCK;
        }
        used=chunk.length-pos;
        if (used) carry.set(chunk.subarray(pos));
      } catch (e) {
        done=true;
        throw e;
      } finally { active=false; }
    }
    push.finish=()=>{
      if (active || used || left || done) throw Error("Incomplete PTQ1_0 tensor");
      done=true;
      stats.tensors++;
    };
    return push;
  }
  return {split, stats};
}
