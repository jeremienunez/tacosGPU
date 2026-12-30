import {admit, defaultContext, plan} from "./admission.mjs";
import {makeLoader} from "./loader.mjs";

// A fresh dedicated worker owns one model and one budget. Account for
// explicit buffer requests, not driver allocations or physical RSS.
function track(budget) {
  const meter={live:0,peak:0,largest:0};
  const known=new WeakMap();
  const create=GPUDevice.prototype.createBuffer, destroy=GPUBuffer.prototype.destroy;
  GPUDevice.prototype.createBuffer=function(desc) {
    if (!Number.isSafeInteger(desc.size)||desc.size<0||meter.live+desc.size>budget) {
      throw Error("GPU allocation budget exceeded");
    }
    const buf=create.call(this,desc);
    known.set(buf,desc.size);
    meter.live+=desc.size;
    meter.peak=Math.max(meter.peak,meter.live);
    meter.largest=Math.max(meter.largest,desc.size);
    return buf;
  };
  GPUBuffer.prototype.destroy=function() {
    meter.live-=known.get(this)??0;
    known.delete(this);
    return destroy.call(this);
  };
  return meter;
}

// The engine must run what was asked: a point measured at another context is not measured.
export function confirm(capabilities, spec, length, fileBytes) {
  const {activation,kvCache,maxSeqLen}=capabilities;
  if(maxSeqLen!==spec.context) throw Error("Context "+maxSeqLen+" is not the requested "+spec.context);
  if(activation!=="int8"||kvCache!=="f32"||length!==fileBytes) {
    throw Error("Unexpected active configuration or truncated file");
  }
}

export async function setup({size, manifest, fileBytes, available, reserve, source, backend, aux, wasm,
  context=defaultContext, ceiling=defaultContext}) {
  const spec=plan(size, manifest, fileBytes, context, ceiling);
  const api=await import(backend);
  const hw=await api.checkWebGPU({powerPreference:"high-performance"});
  if(!hw.available||hw.isFallback) throw Error("Hardware WebGPU required");
  const decision=admit(spec,hw,available,reserve);
  if(decision!=="admit") throw Error(decision);
  const meter=track(available-reserve);
  if (wasm) globalThis.tacosPtq=await makeLoader(wasm);
  let length=0;
  const start=performance.now();
  const engine=await api.createEngine({
    manifest,aux,dataUrl:"weights.gguf",
    fetchStream:async()=>{
      const stream=await source();
      return stream.pipeThrough(new TransformStream({
        transform(piece,target) {
          length+=piece.length;
          if(length>fileBytes) throw Error("Weight stream too long");
          target.enqueue(piece);
        }
      }));
    },
    activation:"int8",kvCache:"f32",maxSeqLen:spec.context,stateCheckpoints:0
  });
  const loadMs=performance.now()-start;
  const {activation,kvCache,maxSeqLen}=engine.capabilities;
  const importer=globalThis.tacosPtq?.stats;
  if (wasm && (importer.blocks!==spec.blocks||importer.tensors!==spec.tensors)) {
    engine.dispose();
    throw Error("Incomplete tensor import "+importer.blocks+" vs "+spec.blocks);
  }
  try {
    confirm(engine.capabilities, spec, length, fileBytes);
  } catch (error) {
    engine.dispose();
    throw error;
  }
  return {engine,meta:{size,hw,loadMs,spec,importer,activation,kvCache,maxSeqLen,fileBytes,
    loader:wasm?"TacosGPU PTQ1_0":"BitGPU",compute:"BitGPU WebGPU"},meter};
}

export async function evaluate(engine,request) {
  const {input,limit,id,family,context=defaultContext}=request;
  if(!Array.isArray(input)||!input.length||input.some(t=>!Number.isInteger(t)||t<0||t>=248320)||
     !Number.isInteger(limit)||limit<1||limit>384||input.length+limit>context) throw Error("Invalid workload");
  const output=[],times=[];
  const now=performance.now();
  const result=await engine.generate(input,{
    maxTokens:limit,temperature:0,stopTokens:[248046,248044],reuseCache:false,reusePrefix:false,
    onToken:t=>{times.push(performance.now()-now);output.push(t);}
  });
  const wallMs=performance.now()-now;
  if (result.reusedTokens!==0||result.tokens.join(" ")!==output.join(" ")||output.length>limit||
    output.some(t=>!Number.isInteger(t)||t<0||t>=248320)) throw Error("Inconsistent response");
  return {id,family,inputTokens:input.length,limit,output,times,wallMs,ttftMs:times[0]??null,
    prefillMs:result.prefillMs,decodeTps:times.length<2?null:1000*(times.length-1)/(times.at(-1)-times[0]),
    stop:output.length===limit?"limit":"eos"};
}
