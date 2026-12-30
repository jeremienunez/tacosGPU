// Values from the three pinned PTQ1_0 manifests. Arithmetic in JS numbers
// so offsets over 4 GiB cannot wrap. Buffers for activations are additional.
export const profiles = {
  "4": {layers:32, hidden:2560, linear:24, heads:32, file:949549920, weights:1135491072, largest:158924800},
  "9": {layers:32, hidden:4096, linear:24, heads:32, file:1997486976, weights:2405877760, largest:254279680},
  "27": {layers:64, hidden:5120, linear:48, heads:48, file:5993834848, weights:7242348544, largest:317849600}
};
// The context ceiling is a setting. Left alone, the plan and its refusals are unchanged.
export const defaultContext=512;
export function plan(size, manifest, fileBytes, context=defaultContext, ceiling=defaultContext) {
  const p=Object.hasOwn(profiles,size) && profiles[size];
  const a=manifest?.arch, hybrid=a?.hybrid;
  if (!p || fileBytes!==p.file || manifest?.version!==2 || a?.model_type!=="qwen3_5" ||
      a.hidden!==p.hidden || a.layers!==p.layers || a.eos!==248046 || a.vocab!==248320 ||
      a.head_dim!==256 || a.kv_heads!==4 || hybrid?.linear_value_heads!==p.heads ||
      hybrid?.linear_head_dim!==128 || hybrid?.conv_kernel!==4 || hybrid?.linear_key_heads!==16 ||
      hybrid?.layer_types?.length!==p.layers || hybrid.layer_types.filter(t=>t==="linear").length!==p.linear ||
      hybrid.layer_types.filter(t=>t==="full").length!==p.layers-p.linear ||
      !Number.isInteger(context) || !Number.isInteger(ceiling) || context<1 || context>ceiling) {
    throw Error("Unsupported hybrid profile");
  }
  let blocks=0,tensors=0;
  const areas=new Map();
  for (const t of Object.values(manifest.tensors)) {
    if(t.kind!=="ternary" && !t.container) continue;
    const r=t.weight;
    if(t.container!=="ptq1_0" || t.block!==128 || t.K%128 || r?.src!=="data" ||
       ![t.N,t.K,r.off,r.len].every(v=>Number.isSafeInteger(v)&&v>0) ||
       r.len!==28*(t.K/128)*t.N || r.off+r.len>fileBytes) throw Error("Invalid PTQ1_0 region");
    if (areas.has(r.off)) {
      if (!a.tie_word_embeddings || areas.get(r.off)!==r.len) throw Error("Unexpected overlap");
      continue;
    }
    areas.set(r.off,r.len);
    blocks+=r.len/28;
    tensors++;
  }
  let end=0;
  for (const [off,len] of Array.from(areas).sort((a,b)=>a[0]-b[0])) {
    if (off<end) throw Error("PTQ1_0 overlap");
    end=off+len;
  }
  if(tensors!== (size==="4"?201:size==="9"?202:402)) throw Error("Incomplete PTQ1_0 manifest");
  const kvBytes=(p.layers-p.linear)*2*context*a.head_dim*a.kv_heads*4;
  const recurrentBytes=p.linear*4*(p.heads*128*128+(4-1)*(2*16+p.heads)*128);
  const fixedBytes=p.weights+kvBytes+recurrentBytes;
  return {blocks,tensors,packedBytes:blocks*28,expandedBytes:blocks*34,kvBytes,recurrentBytes,
    fixedBytes,largest:p.largest,context};
}

export function admit(p, limits, availableBytes, reserveBytes) {
  if (![p.fixedBytes,p.largest,limits.maxBufferSize,limits.maxStorageBufferBindingSize,
    availableBytes,reserveBytes].every(v=>Number.isSafeInteger(v)&&v>0)) return "missing-budget";
  if (p.largest>Math.min(limits.maxBufferSize,limits.maxStorageBufferBindingSize)) return "binding-limit";
  return p.fixedBytes>availableBytes-reserveBytes?"memory-budget":"admit";
}
