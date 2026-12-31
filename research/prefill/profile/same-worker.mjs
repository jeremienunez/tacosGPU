// Diagnostic only. One verified model, one set of buffers and both
// pipelines stay resident. Only this in-memory copy has a policy override.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { withGpu } from "./browser.mjs";
import { workload } from "../../../web/gpu/tests/workload.mjs";
import { specialize } from "../prompt.mjs";

const session=Number(process.env.SESSION);
assert.ok([1,2,3].includes(session),"SESSION must be 1, 2 or 3");
assert.equal(process.env.VENDOR,"intel");
assert.ok(process.env.TACOSGPU_BONSAI_GGUF);
const {prompt,digest}=workload("384");
const folder="artifacts/one-worker";
execFileSync(process.execPath,["research/prefill/build.mjs",folder],{
  env:{...process.env,SPAN:"16",SPLIT:"1",PREFILL_PROFILE:"auto",
    SHARE_KV:"auto",FUSE_PACK:"0",ATTENTION_SYNC:"original"},
});

const assets=new Map();
for (const name of ["index.mjs","worker.mjs","webgpu.wasm","gpu/device.mjs","gpu/generation.mjs",
  "gpu/graph.mjs","gpu/tables.mjs","gpu/state.wgsl","gpu/products.wgsl"]) {
  let source=readFileSync(folder+"/"+name);
  if (name==="gpu/graph.mjs") {
    const rule="score && extra.pipeline !== undefined && Math.ceil(length/32) === 16";
    source=specialize(source.toString(),"const paired = "+rule+";",
      `const paired = self.policy === "adaptive" ? (${rule}) : score && self.policy === "shared";`);
  }
  assets.set("/"+name,source);
}

const report=await withGpu(assets,async(page,info)=>{
  assert.equal(info.architecture,"xe-lpg");
  await page.setInputFiles("input",process.env.TACOSGPU_BONSAI_GGUF);
  const backend=await page.evaluate(async()=>{
    const api=await import("./index.mjs");
    window.model=await api.loadBonsai(document.querySelector("input").files[0],
      {backend:"webgpu",precision:"int8",gpuBudgetBytes:360846312,context:512});
    return model.backend;
  });
  assert.equal(backend,"webgpu");
  assert.equal(page.workers().length,1);
  const [worker]=page.workers();
  await page.context().setOffline(true);
  const names=["control","shared","adaptive"];
  const rows=[];
  for (let round=0;round<9;round++) for (let slot=0;slot<3;slot++) {
    const name=names[(round+slot+session-1)%3];
    // Switching the test policy and all readback checks are outside timing.
    await worker.evaluate(value=>{self.policy=value;},name);
    const data=await page.evaluate(async text=>{
      let n;
      const ids=[], times=[];
      const t=performance.now();
      const r=await model.generate(text,{maxNewTokens:128,onPrefill:v=>n=v,
        onToken:token=>{times.push(performance.now()-t);ids.push(token.id);}});
      return {elapsed:performance.now()-t,ids,times,n,stop:r.stop,gpu:r.gpu};
    },prompt);
    assert.equal(data.n,384);
    assert.equal(data.stop,"limit");
    assert.equal(data.ids.length,128);
    assert.equal(createHash("sha256").update(data.ids.join(" ")).digest("hex"),digest);
    assert.equal(data.gpu.attentionMode,"adaptive");
    assert.equal(data.gpu.sharedSteps,{control:0,shared:128,adaptive:31}[name]);
    assert.equal(data.gpu.gpuBytes,360846312);
    assert.equal(data.gpu.readbacks,17);
    assert.equal(data.gpu.dispatches,55472);
    const ttft=data.times[0];
    const rate=127000/(data.times.at(-1)-ttft);
    assert.ok(ttft>0 && Number.isFinite(rate) && rate>0 && data.elapsed>=data.times.at(-1));
    rows.push({session,round:round+1,order:slot+1,name,shared_steps:data.gpu.sharedSteps,
      phase:round===0?"first":round<=3?"warmup":"measured",
      ttft_ms:ttft,decode_tps:rate,elapsed_ms:data.elapsed});
    console.log(session,round+1,name,rate.toFixed(2),data.elapsed.toFixed(1));
  }
  await page.evaluate(()=>model.dispose());
  return {info,digest,rows};
});
writeFileSync(folder+"-"+session+".json",JSON.stringify(report,null,2)+"\n");
