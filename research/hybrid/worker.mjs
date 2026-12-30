import {setup,evaluate} from "./runner.mjs";
let busy=false, state;
async function get(path) {
  const r=await fetch(path,{cache:"no-store"});
  if(!r.ok) throw Error("Unavailable resource");
  return r;
}
self.onmessage=async({data})=>{
  if(busy) return self.postMessage({type:"error",error:"Concurrent calls"});
  busy=true;
  try {
    if(data.type==="load"&&!state) {
      const manifest=await (await get("./manifest.json")).json();
      const aux=await (await get("./aux.bin")).arrayBuffer();
      const wasm=data.custom?await (await get("./ptq.wasm")).arrayBuffer():null;
      const source=async()=>data.file?data.file.stream():(await get("./weights.gguf")).body;
      state=await setup({...data,manifest,aux,source,backend:"./engine.mjs",wasm});
      self.postMessage({type:"ready",...state.meta,buffers:state.meter});
    } else if(data.type==="generate"&&state) {
      const sample=await evaluate(state.engine,data.request);
      self.postMessage({type:"result",...sample,buffers:state.meter});
    } else if(data.type==="dispose"&&state) {
      state.engine.dispose();
      self.postMessage({type:"closed"});
      self.close();
    } else throw Error("Invalid state");
  } catch(e) {
    self.postMessage({type:"error",error:String(e.message||e).slice(0,320)});
  } finally {busy=false;}
};
