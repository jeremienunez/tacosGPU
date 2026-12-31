// Change the active threshold outside each timed request. The worker's
// original measured decision stays intact, including a null threshold.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { withGpu } from "./browser.mjs";
import { schedule, sharedSteps, summarize } from "./impact.mjs";
import { workload } from "../../../web/gpu/tests/workload.mjs";
import { specialize } from "../prompt.mjs";

const session=Number(process.env.SESSION);
const plan=schedule(session);
assert.equal(process.env.VENDOR,"intel");
assert.ok(process.env.TACOSGPU_BONSAI_GGUF);
const {prompt,digest}=workload("384");
const folder="artifacts/impact";
execFileSync(process.execPath,["research/prefill/build.mjs",folder],{
  env:{...process.env,SPAN:"16",SPLIT:"1",PREFILL_PROFILE:"auto",
    SHARE_KV:"calibrate",FUSE_PACK:"0",ATTENTION_SYNC:"original"},
});
const sha=value=>createHash("sha256").update(value).digest("hex");
const assets=new Map();
for (const name of ["index.mjs","worker.mjs","webgpu.wasm","gpu/device.mjs","gpu/generation.mjs",
  "gpu/graph.mjs","gpu/tables.mjs","gpu/state.wgsl","gpu/products.wgsl"]) {
  let source=readFileSync(folder+"/"+name);
  if (name==="gpu/graph.mjs") {
    const anchor="async function tune(memory, tables, checked) {";
    source=specialize(source.toString(),anchor,`let activeThreshold;
  self.selectImpactPolicy = name => {
    activeThreshold = {original:null, calibrated:calibration.threshold, shared:1, fixed481:481}[name];
    if (activeThreshold === undefined) throw Error("Unknown policy");
    return calibration;
  };
  ${anchor}`);
    source=specialize(source,"calibration.threshold !== null && length >= calibration.threshold",
      "activeThreshold !== null && length >= activeThreshold");
  }
  assets.set("/"+name,source);
}

const report=await withGpu(assets,async(page,info)=>{
  assert.equal(info.architecture,"xe-lpg");
  await page.setInputFiles("input",process.env.TACOSGPU_BONSAI_GGUF);
  const load_ms=await page.evaluate(async()=>{
    const api=await import("./index.mjs");
    const start=performance.now();
    window.model=await api.loadBonsai(document.querySelector("input").files[0],
      {backend:"webgpu",precision:"int8",gpuBudgetBytes:360846312,context:512});
    if (model.backend!=="webgpu") throw Error("WebGPU required");
    return performance.now()-start;
  });
  assert.equal(page.workers().length,1);
  const [worker]=page.workers();
  await page.context().setOffline(true);
  const calibration=await worker.evaluate(()=>self.selectImpactPolicy("calibrated"));
  console.log("Decision",session,calibration.threshold,calibration.reason,calibration.elapsedMs);
  const rows=[];
  let pipeline_ms;
  for (const slot of plan) {
    const decision=await worker.evaluate(name=>self.selectImpactPolicy(name),slot.name);
    assert.deepEqual(decision,calibration);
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
    const output_sha=sha(data.ids.join(" "));
    assert.equal(output_sha,digest);
    const {gpu}=data;
    assert.equal(gpu.attentionMode,"calibrated");
    assert.deepEqual(gpu.calibration,calibration);
    pipeline_ms ??= gpu.extraPipelineMs;
    assert.equal(gpu.extraPipelineMs,pipeline_ms);
    assert.equal(gpu.sharedSteps,sharedSteps(slot.name,calibration.threshold));
    assert.equal(gpu.gpuBytes,360846312);
    assert.equal(gpu.precision,"int8");
    assert.equal(gpu.heads,128);
    assert.equal(gpu.readbacks,17);
    assert.equal(gpu.dispatches,55472);
    assert.ok(data.times.every((v,i,a)=>Number.isFinite(v) && (!i || v>=a[i-1])));
    const ttft=data.times[0];
    const rate=127000/(data.times.at(-1)-ttft);
    rows.push({...slot,output_sha,shared_steps:gpu.sharedSteps,
      ttft_ms:ttft,decode_tps:rate,elapsed_ms:data.elapsed});
    console.log(session,slot.round,slot.name,gpu.sharedSteps,rate.toFixed(2),data.elapsed.toFixed(1));
  }
  await page.evaluate(()=>model.dispose());
  return {session,info,load_ms,pipeline_ms,calibration,rows,
    hashes:Object.fromEntries([...assets].map(([name,value])=>[name,sha(value)]))};
});
console.table(summarize(report));
writeFileSync(folder+"-"+session+".json",JSON.stringify(report,null,2)+"\n");
