import {upload} from "./weights.mjs";
import {graph} from "./graph.mjs";

export async function create(file,model,wasm,budget) {
  const adapter=await navigator.gpu?.requestAdapter({powerPreference:"high-performance"});
  if(!adapter||adapter.info.isFallbackAdapter)throw Error("Hardware WebGPU required");
  const cap=adapter.limits;
  const max=Math.max(...model.tensors.map(t=>t.type===143?t.length/28*32:t.length));
  if(!Number.isSafeInteger(budget)||budget<=0||Math.min(cap.maxBufferSize,cap.maxStorageBufferBindingSize)<max)throw Error("Budget or binding limit");
  const requiredLimits={maxBufferSize:max,maxStorageBufferBindingSize:max};
  const gpu=await adapter.requestDevice({requiredLimits});
  let bytes=0,live=true,running=false,problem=null;
  gpu.lost.then(info=>{problem=Error("GPU lost: "+info.message);});
  gpu.addEventListener('uncapturederror',e=>{problem=e.error;console.error(e.error.message);});
  const alloc=(size,usage=GPUBufferUsage.STORAGE|GPUBufferUsage.COPY_DST|GPUBufferUsage.COPY_SRC)=>{
    if(!Number.isSafeInteger(size)||size<=0||size%4||size>max||bytes+size>budget)throw Error("GPU allocation refused");
    bytes+=size;
    return gpu.createBuffer({size,usage});
  };
  const dispose=()=>{if(live)gpu.destroy();live=false;};
  let schedule,stage;
  const start=performance.now();
  try{
    gpu.pushErrorScope("out-of-memory");gpu.pushErrorScope("validation");
    const weights=await upload(gpu,alloc,model,file,wasm);
    console.log("loaded",weights.stats.blocks,bytes);
    stage=alloc(4,GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ);
    schedule=graph(gpu,alloc,model,weights);
    const err=await gpu.popErrorScope()??await gpu.popErrorScope();
    if(err||problem)throw err??problem;
  }catch(e){dispose();throw e;}
  const {body,predict,state,next,memory}=schedule;

  async function generate(input,limit,signal){
    if(!live||running||!Array.isArray(input)||input.length===0||!Number.isInteger(limit)||limit<1||
      input.length+limit>512||!input.every(t=>Number.isInteger(t)&&t>=0&&t<248320))throw Error("Invalid request");
    running=true;
    const tokens=[],times=[];
    const began=performance.now();
    try{
      gpu.queue.writeBuffer(state,0,Uint32Array.from([0,0,0,0,...input]));
      const initial=gpu.createCommandEncoder();
      for(const b of memory)initial.clearBuffer(b);
      gpu.queue.submit([initial.finish()]);
      for(let pos=0;tokens.length<limit;){
        signal?.throwIfAborted();if(problem)throw problem;
        const emit=pos>=input.length-1;
        const steps=emit?1:Math.min(8,input.length-1-pos);
        const command=gpu.createCommandEncoder();
        const pass=command.beginComputePass();
        for(let i=0;i<steps;i++){
          for(const op of body)op(pass);
          if(emit){for(const op of predict)op(pass);}
          else next(pass);
        }
        pass.end();
        pos+=steps;
        if(emit)command.copyBufferToBuffer(state,(pos+4)*4,stage,0,4);
        gpu.queue.submit([command.finish()]);
        if(!emit){await gpu.queue.onSubmittedWorkDone();continue;}
        await stage.mapAsync(GPUMapMode.READ);
        const id=new Uint32Array(stage.getMappedRange())[0];stage.unmap();
        signal?.throwIfAborted();if(problem)throw problem;
        if(id===248046||id===248044)break;
        if(id>=248320)throw Error("Invalid choice");
        tokens.push(id);times.push(performance.now()-began);
      }
      return {tokens,times,ttft:times[0]??null,elapsed:performance.now()-began,
        rate:tokens.length>1?1000*(tokens.length-1)/(times.at(-1)-times[0]):null};
    }finally{running=false;}
  }
  return {generate,dispose,bytes,loadMs:performance.now()-start};
}
