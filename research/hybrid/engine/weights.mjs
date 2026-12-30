import {makeLoader} from "./loader.mjs";

// A fixed amount of host staging per chunk. Only send verified bytes
// and wait for queued writes before reading ahead.
export async function upload(device,alloc,config,file,wasm){
  const loader=await makeLoader(wasm), weights={}, masks={};
  if(file.size!==config.bytes)throw Error("Wrong model size");
  for(const [width,values] of Object.entries(config.signs)){
    const mask=alloc(4*values.length);
    device.queue.writeBuffer(mask,0,new Float32Array(values));
    masks[width]=mask;
  }
  const bytes=config.tensors.reduce((n,t)=>n+t.length*(t.type===143?34/28:1),0);
  let current=0,push=null;
  function start(desc){
    const tensor={...desc};
    weights[desc.name]=tensor;
    if(desc.type===0)tensor.data=alloc(desc.length);
    else{
      tensor.bits=alloc(desc.length/28*32);
      tensor.scale=alloc(desc.length/28*2);
      let planes=0,scales=0,odd=null;
      push=loader.split(chunk=>{
        device.queue.writeBuffer(tensor.bits,planes,chunk);planes+=chunk.length;
      },chunk=>{
        if(odd){
          const both=new Uint8Array(chunk.length+2);
          both.set(odd);both.set(chunk,2);chunk=both;odd=null;
        }
        const aligned=chunk.length-chunk.length%4;
        if(aligned<chunk.length)odd=chunk.slice(aligned);
        if(aligned)device.queue.writeBuffer(tensor.scale,scales,chunk,0,aligned);
        scales+=aligned;
      },desc.length);
    }
    return tensor;
  }
  let pending;
  for(let i=0;i<config.checks.length;i++){
    const offset=i*config.span;
    const end=Math.min(config.bytes,offset+config.span);
    const chunk=await file.slice(offset,end).arrayBuffer();
    const hash=new Uint8Array(await crypto.subtle.digest("SHA-256",chunk));
    if([...hash].map(b=>b.toString(16).padStart(2,"0")).join("")!==config.checks[i])throw Error("Chunk mismatch");
    while(current<config.tensors.length){
      const t=config.tensors[current];
      if(t.offset>=end)break;
      if(!pending) pending=start(t);
      const begin=Math.max(offset,t.offset),last=Math.min(end,t.offset+t.length);
      const piece=new Uint8Array(chunk,begin-offset,last-begin);
      if(t.type===143)push(piece);else device.queue.writeBuffer(pending.data,begin-t.offset,piece);
      if(last<t.offset+t.length)break;
      if(t.type===143)push.finish();
      pending=null;current++;
    }
    if(i%4===3)await device.queue.onSubmittedWorkDone();
  }
  if(current!==config.tensors.length||pending)throw Error("Truncated model");
  await device.queue.onSubmittedWorkDone();
  return {weights,masks,bytes,stats:loader.stats};
}
