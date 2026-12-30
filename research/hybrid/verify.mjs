// Offline comparison against a separately supplied pinned BitGPU module.
// Usage: node verify.mjs ptq.wasm /path/to/bitgpu.mjs manifest.json model.gguf
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync,openSync,readSync,closeSync,statSync} from "node:fs";
import {referenceSHA} from "./adapter.mjs";
import {makeLoader} from "./loader.mjs";
import {plan} from "./admission.mjs";

const [wasm, reference, manifestPath, model]=process.argv.slice(2);
const bytes=readFileSync(reference);
assert.equal(createHash("sha256").update(bytes).digest("hex"),referenceSHA);
const exportsText=bytes.toString("utf8")+"\nexport {splitPtq10,ternaryPlanes};\n";
const {splitPtq10,ternaryPlanes}=await import("data:text/javascript;base64,"+Buffer.from(exportsText).toString("base64"));
const manifest=JSON.parse(readFileSync(manifestPath));
const size=manifest.data_file.match(/-(4|9|27)B-/)[1];
const spec=plan(size,manifest,statSync(model).size);
const {split,stats}=await makeLoader(readFileSync(wasm));
const fd=openSync(model,'r');
const readBuffer=Buffer.alloc(1024*1024+3);
const seen=new Set(), output=createHash('sha256');
try {
  for (const t of Object.values(manifest.tensors)) {
    if(t.container!=="ptq1_0"||seen.has(t.weight.off)) continue;
    const {off,len}=t.weight;
    seen.add(off);
    const planes=[],scales=[];
    const expected=splitPtq10(ternaryPlanes(b=>planes.push(b)),b=>scales.push(b));
    const actual=split(b=>{
      const target=planes[0];
      assert.ok(target && Buffer.from(b.buffer,b.byteOffset,b.length).equals(target.subarray(0,b.length)));
      if(target.length===b.length) planes.shift(); else planes[0]=target.subarray(b.length);
    },b=>{
      const target=scales[0];
      assert.ok(target && Buffer.from(b.buffer,b.byteOffset,b.length).equals(target.subarray(0,b.length)));
      if(target.length===b.length) scales.shift(); else scales[0]=target.subarray(b.length);
    },len);
    for(let i=0;i<len;) {
      const n=readSync(fd,readBuffer,0,Math.min(readBuffer.length,len-i),off+i);
      assert.ok(n>0);
      const chunk=readBuffer.subarray(0,n);
      output.update(chunk);
      expected(chunk);
      actual(chunk);
      assert.equal(planes.length+scales.length,0);
      i+=n;
    }
    actual.finish();
  }
} finally {closeSync(fd);}
assert.equal(stats.tensors,spec.tensors);
assert.equal(stats.blocks,spec.blocks);
console.log(JSON.stringify({size,verifiedPackedSha256:output.digest("hex"),spec,stats}));
