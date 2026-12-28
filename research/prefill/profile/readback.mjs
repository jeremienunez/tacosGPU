// Test-only worker hook. Never write the patched source into a bundle.
import { specialize } from "../prompt.mjs";

// State.packed aligns to 16 bytes. Read only after generation
// returns. The worker stays idle until the last score row is checked.
function snapshot(count, device, state) {
  const packed=Math.ceil((2+512+2048+6144+4096)/4)*4;
  const logits=packed+48*40+12288;
  const bytes=151669*4;
  const copy=device.createBuffer({size:count*4+bytes,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ});
  const enc=device.createCommandEncoder();
  enc.copyBufferToBuffer(state,8,copy,0,count*4);
  enc.copyBufferToBuffer(state,logits*4,copy,count*4,bytes);
  device.queue.submit([enc.finish()]);
  return copy.mapAsync(GPUMapMode.READ).then(()=>{
    const data=new Uint8Array(copy.getMappedRange());
    let binary="";
    for (let i=0;i<data.length;i+=8192) binary+=String.fromCharCode(...data.subarray(i,i+8192));
    return btoa(binary);
  }).finally(()=>copy.destroy());
}

export function withScores(source) {
  const anchor="const { state, readers } = memory;";
  return specialize(source.toString(),anchor,anchor+
    "\nself.scoresForTest = count => ("+snapshot.toString()+")(count,device,state);");
}
