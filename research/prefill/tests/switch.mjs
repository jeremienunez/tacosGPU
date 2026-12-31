// Hardware replay outside the performance runs. Read the actual grid
// and compare last-position scores on either side of the transition.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { workload } from "../../../web/gpu/tests/workload.mjs";
import { withGpu } from "../profile/browser.mjs";
import { compare, decodeRow } from "../profile/scores.mjs";
import { withScores } from "../profile/readback.mjs";

const assets = new Map();
const tuning = process.env.SHARE_KV === "calibrate";
const candidate = tuning ? "tuned" : "adaptive";
const paths = ["control",candidate];
for (const name of paths) {
  for (const file of ["index.mjs","worker.mjs","webgpu.wasm","gpu/device.mjs","gpu/generation.mjs",
    "gpu/graph.mjs","gpu/tables.mjs","gpu/state.wgsl","gpu/products.wgsl"]) {
    const source = readFileSync("artifacts/"+name+"/"+file);
    assets.set("/"+name+"/"+file,file==="gpu/generation.mjs" ? withScores(source) : source);
  }
}

const cases = [
  [384,128], [384,96], [384,97], [384,98], [384,99], [384,104],
  // The eight predictions following the first one include 479..486.
  [478,9], [482,1],
  ...(tuning ? [[494,9],[502,9]] : []),
  [511,1], [128,128],
];
const report = await withGpu(assets, async (page,info) => {
  const eligible = info.vendor==="intel" && info.architecture==="xe-lpg";
  const controls = new Map();
  const checks = [];
  let decision;
  await page.setInputFiles("input",process.env.TACOSGPU_BONSAI_GGUF);
  for (const path of paths) {
    const backend = await page.evaluate(async path => {
      const api = await import("./"+path+"/index.mjs");
      window.model = await api.loadBonsai(document.querySelector("input").files[0],
        {backend:"webgpu",precision:"int8",gpuBudgetBytes:360846312,context:512});
      return model.backend;
    },path);
    assert.equal(backend,"webgpu");
    const worker = page.workers().find(w=>w.url().endsWith("/"+path+"/worker.mjs"));
    assert.ok(worker);
    await worker.evaluate(()=>{
      const dispatch = GPUComputePassEncoder.prototype.dispatchWorkgroups;
      GPUComputePassEncoder.prototype.dispatchWorkgroups = function(x,y,z) {
        if (x===8 && y===16) self.sharedCalls++;
        return dispatch.call(this,x,y,z);
      };
    });
    await page.context().setOffline(true);
    for (const [n,quota] of cases) {
      const fixture = n<=384 ? workload(String(n)) : null;
      await worker.evaluate(()=>{self.sharedCalls=0;});
      const result = await page.evaluate(async ({prompt,quota})=>{
        const ids=[];
        let count;
        const r = await model.generate(prompt,{
          maxNewTokens:quota, onPrefill:x=>count=x, onToken:t=>ids.push(t.id),
        });
        return {count,ids,stop:r.stop,gpu:r.gpu};
      },{prompt:fixture?.prompt ?? " a".repeat(n),quota});
      assert.equal(result.count,n);
      assert.equal(result.stop,"limit");
      assert.equal(result.ids.length,quota);
      if (quota===128) {
        assert.equal(createHash("sha256").update(result.ids.join(" ")).digest("hex"),fixture.digest);
      }
      if (tuning && path===candidate) {
        assert.equal(result.gpu.attentionMode,"calibrated");
        decision ??= result.gpu.calibration;
        assert.deepEqual(result.gpu.calibration,decision);
      }
      const threshold = path==="control" ? null : tuning ? decision.threshold : eligible ? 481 : null;
      const stepsFrom = first => first==null ? 0 : Math.min(quota,Math.max(0,n+quota-first));
      const paired = stepsFrom(threshold);
      const calls = await worker.evaluate(()=>self.sharedCalls);
      // The observed 8 × 16 grid counts only the last stripe. The
      // threshold may also activate paired groups in earlier stripes.
      const lastStripe = threshold==null ? 0 : stepsFrom(Math.max(481,threshold));
      assert.equal(calls,28*lastStripe);
      if (path===candidate) assert.equal(result.gpu.sharedSteps,paired);
      const bytes = Buffer.from(await worker.evaluate(n=>self.scoresForTest(n),n),"base64");
      if (fixture) assert.deepEqual(fixture.input.map((_,i)=>bytes.readUInt32LE(i*4)),fixture.input);
      const raw = bytes.subarray(n*4);
      const key = n+"-"+quota;
      if (path==="control") controls.set(key,{ids:result.ids,raw});
      else {
        const ref=controls.get(key);
        assert.deepEqual(result.ids,ref.ids);
        const metrics=compare(decodeRow(ref.raw),decodeRow(raw));
        assert.equal(metrics.actual,result.ids.at(-1));
        assert.ok(raw.equals(ref.raw),"changed final logits at "+key);
        checks.push({n,quota,last:n+quota-1,paired,calls,maximum:metrics.maximum});
      }
    }
    const closed=worker.waitForEvent("close");
    await page.evaluate(()=>model.dispose());
    await closed;
    await page.context().setOffline(false);
  }
  return {info,checks,decision};
});
writeFileSync("artifacts/"+(tuning?"calibration":"switch")+"-"+report.info.vendor+".json",JSON.stringify(report,null,2)+"\n");
console.log(report.info.vendor,report.checks.length,"full rows matched across boundary cases and restart");
