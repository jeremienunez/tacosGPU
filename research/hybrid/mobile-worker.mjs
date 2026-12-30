import {setup,evaluate} from "./runner.mjs";
import {decoder} from "./decode.mjs";
import {score} from "./score.mjs";

// A selected file is verified a bounded slice at a time. Never copy a
// 27B GGUF into a single ArrayBuffer. The page carries only chunk hashes.
function checkedFile(file, checks) {
  let index=0, start=0;
  const span=4*1024*1024;
  if (checks.length!==Math.ceil(file.size/span)) throw Error("Taille de fichier non conforme.");
  return new ReadableStream({
    async pull(controller) {
      if(start===file.size) { controller.close();return; }
      const bytes=await file.slice(start,start+span).arrayBuffer();
      const sum=await crypto.subtle.digest("SHA-256",bytes);
      const hex=Array.from(new Uint8Array(sum),v=>v.toString(16).padStart(2,"0")).join("");
      if(hex!==checks[index++])throw Error("Fichier incorrect ou endommagé.");
      controller.enqueue(new Uint8Array(bytes));
      start+=bytes.byteLength;
      if(index%16===0||start===file.size)self.postMessage({type:"progress",loaded:start});
    }
  });
}

let state,decode,busy=false;
self.onmessage=async({data})=>{
  if(busy) return self.postMessage({type:"error",error:"Opération concurrente."});
  busy=true;
  try {
    if(data.type==="load"&&!state) {
      const {file,size,manifest,checks,aux,wasm,backend,available,reserve}=data;
      state=await setup({manifest,size,fileBytes:file.size,available,reserve,backend,aux,wasm,
        source:async()=>checkedFile(file,checks)});
      decode=await decoder(file,size);
      self.postMessage({type:"ready",...state.meta,buffers:state.meter});
    } else if(data.type==="run"&&state) {
      const result=await evaluate(state.engine,data.request);
      const text=decode(result.output);
      const grade=score(result.family,data.answer,text,result.stop);
      self.postMessage({type:"result",...result,text,grade,buffers:state.meter});
    } else throw Error("État invalide.");
  } catch(e) {
    self.postMessage({type:"error",error:String(e.message||e).slice(0,320)});
  } finally {busy=false;}
};
