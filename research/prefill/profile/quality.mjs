// Served only from a throwaway loopback origin. The test readback hook
// never enters the builds used for generation or performance measurements.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { withGpu } from "./browser.mjs";
import { compare, decodeRow, records, vocabulary } from "./scores.mjs";
import { specialize } from "../prompt.mjs";

const fixture = file => readFileSync(new URL("../../../fixtures/bonsai-1.7b/"+file,import.meta.url),"utf8");
const {prompts} = JSON.parse(fixture("prompts.json"));
const cases=prompts.filter(p=>p.special===false);
const headers=fixture("reference_outputs.tsv").split("\n").filter(line=>line.startsWith("tokens\t") &&
  line.split("\t")[2]==="plain");
const oracle=records(readFileSync(process.argv[2] ?? "artifacts/reference.bin"),headers);
assert.equal(cases.length,13);
assert.deepEqual([...oracle.keys()],cases.map(p=>p.name));
assert.ok(process.env.TACOSGPU_BONSAI_GGUF,"set TACOSGPU_BONSAI_GGUF");

// State.packed aligns to 16 bytes. Only one request with quota 1 can
// precede this hook. The worker is idle until the row is checked.
function snapshot(count, device, state) {
  const packed=Math.ceil((2+512+2048+6144+4096)/4)*4;
  const logits=packed+48*40+12288;
  const bytes=151669*4;
  const copy=device.createBuffer({size:count*4+bytes,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ});
  const enc=device.createCommandEncoder();
  enc.copyBufferToBuffer(state,8,copy,0,count*4);
  enc.copyBufferToBuffer(state,logits*4,copy,count*4,bytes);
  device.queue.submit([enc.finish()]);
  return copy.mapAsync(GPUMapMode.READ).then(()=>{
    const data=new Uint8Array(copy.getMappedRange());
    let binary="";
    for (let i=0;i<data.length;i+=8192) binary+=String.fromCharCode(...data.subarray(i,i+8192));
    return btoa(binary);
  }).finally(()=>copy.destroy());
}

const paths=["f32","original","scratch","recycle","shared","fusion","combined"];
const assets=new Map();
for (const name of paths) {
  const folder = name === "f32" ? "web" : "quality-" + name;
  if (name !== "f32") {
    const env = {
      ...process.env, SPAN:"16", SPLIT:"1", PREFILL_PROFILE:"auto",
      SHARE_KV:["shared","combined"].includes(name) ? "1" : "0",
      FUSE_PACK:["fusion","combined"].includes(name) ? "1" : "0",
      ATTENTION_SYNC:["scratch","recycle"].includes(name) ? name : "original",
    };
    execFileSync(process.execPath, ["research/prefill/build.mjs","artifacts/"+folder],{env});
  }
  for (const file of ["index.mjs","worker.mjs","webgpu.wasm","gpu/device.mjs","gpu/generation.mjs",
    "gpu/graph.mjs","gpu/tables.mjs","gpu/state.wgsl","gpu/products.wgsl"]) {
    let source=readFileSync("artifacts/"+folder+"/"+file);
    if (file==="gpu/generation.mjs") {
      const anchor="const { state, readers } = memory;";
      source=specialize(source.toString(),anchor,anchor+
        "\nself.scoresForTest = count => ("+snapshot.toString()+")(count,device,state);");
    }
    assets.set("/"+name+"/"+file,source);
  }
}

const report=await withGpu(assets,async (page,info)=>{
  const rows=[];
  const controls=new Map();
  await page.setInputFiles("input",process.env.TACOSGPU_BONSAI_GGUF);
  for (const name of paths) {
    const precision=name==="f32"?"f32":"int8";
    const backend=await page.evaluate(async ({name,precision})=>{
      const api=await import("./"+name+"/index.mjs");
      window.model=await api.loadBonsai(document.querySelector("input").files[0],
        {backend:"webgpu",precision,gpuBudgetBytes:360846312});
      return model.backend;
    },{name,precision});
    assert.equal(backend,"webgpu");
    const worker=page.workers().find(w=>w.url().endsWith("/"+name+"/worker.mjs"));
    assert.ok(worker);
    const adapter=await worker.evaluate(async()=>{
      const a=await navigator.gpu.requestAdapter({powerPreference:"high-performance"});
      return [a.info.vendor,a.info.architecture,a.info.isFallbackAdapter];
    });
    assert.deepEqual(adapter,[info.vendor,info.architecture,false]);
    await page.context().setOffline(true);
    for (const item of cases) {
      const {ids,scores}=oracle.get(item.name);
      const result=await page.evaluate(async text=>{
        let count, id;
        const r=await model.generate(text,{maxNewTokens:1,onPrefill:n=>count=n,onToken:t=>id=t.id});
        return {count,id:r.stop==="eos"?151645:id,precision:r.gpu.precision};
      },item.text);
      assert.equal(result.precision,precision);
      assert.equal(result.count,ids.length);
      const bytes=Buffer.from(await worker.evaluate(n=>self.scoresForTest(n),ids.length),"base64");
      assert.deepEqual(ids.map((_,i)=>bytes.readUInt32LE(i*4)),ids);
      const raw=bytes.subarray(ids.length*4);
      const row=decodeRow(raw);
      const metrics=compare(scores,row);
      assert.equal(metrics.actual,result.id,"winner disagrees with returned ID");
      if (name==="original") controls.set(item.name,raw);
      const same=name==="f32"?null:raw.equals(controls.get(item.name));
      rows.push({kernel:name,fixture:item.name,tokens:ids.length,identicalToInt8:same,...metrics});
    }
    const closed=worker.waitForEvent("close");
    await page.evaluate(()=>model.dispose());
    await closed;
    await page.context().setOffline(false);
    const subset=rows.filter(r=>r.kernel===name);
    console.log(name, subset.filter(r=>r.match).length,"of",subset.length,"CPU winners, mean KL",
      subset.reduce((sum,r)=>sum+r.kl,0)/subset.length,
      "changed INT8 rows",subset.filter(r=>r.identicalToInt8===false).length);
  }
  return {info,vocabulary,rows};
});
writeFileSync("artifacts/quality-"+report.info.vendor+".json",JSON.stringify(report,null,2)+"\n");
for (const r of report.rows.filter(r=>r.kernel!=="f32")) {
  const control=report.rows.find(c=>c.kernel==="original" && c.fixture===r.fixture);
  assert.equal(r.actual,control.actual,"new winner on "+r.kernel+" / "+r.fixture);
}
