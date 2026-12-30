// Create explicit, non-aliasing WebGPU dispatches for a fixed model.
// Binding names prefixed with '+' are writable. No optional GPU features.
export function program(gpu) {
  const cache=new Map();
  return function kernel(label,layout,threads,body,helpers="") {
    const declarations=layout.split(" ").map((spec,i)=>{
      const [name,type="f32"]=spec.replace(/^\+/,"").split(":");
      const mode=spec.startsWith("+")?"read_write":"read";
      return "@group(0) @binding("+i+") var<storage,"+mode+"> "+name+":array<"+type+">;";
    });
    const code=[...declarations,helpers,
      "@compute @workgroup_size("+threads+") fn main(",
      "@builtin(local_invocation_index) t:u32,@builtin(workgroup_id) g:vec3u,",
      "@builtin(global_invocation_id) id:vec3u){",body,"}"].join("\n");
    if(cache.has(code))return cache.get(code);
    const module=gpu.createShaderModule({code,label});
    const pipeline=gpu.createComputePipeline({label,layout:"auto",compute:{module,entryPoint:"main"}});
    const factory=(x,buffers,y=1)=>{
      const bind=gpu.createBindGroup({label,layout:pipeline.getBindGroupLayout(0),
        entries:buffers.map((buffer,binding)=>({binding,resource:{buffer}}))});
      return pass=>{
        pass.setPipeline(pipeline);pass.setBindGroup(0,bind);pass.dispatchWorkgroups(x,y);
      };
    };
    cache.set(code,factory);
    return factory;
  };
}

export function sumTree(n,op="s[t]+s[t+i]") {
  return `workgroupBarrier();
    for(var i=${n/2}u;i>0u;i>>=1u){
      if(t<i){s[t]=${op};}
      workgroupBarrier();
    }`;
}
