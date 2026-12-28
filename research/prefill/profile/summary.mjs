// Recompute compact per-device statistics. Require the complete matrix,
// including the original order and all timing slots, before summarizing.
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { sweep } from "./lengths.mjs";
import { names, rotate } from "./kernels.mjs";

const vendor = process.argv[2];
assert.ok(["intel","nvidia"].includes(vendor),"pass intel or nvidia");
const load = name => JSON.parse(readFileSync("artifacts/"+name+"-"+vendor+".json","utf8"));
const {lengths,prefix} = sweep(process.argv[3]);
const {info,errors,rows} = load(prefix);
assert.equal(info.vendor,vendor);
assert.equal(info.timestamps,true);
const median = xs => {
  const values = xs.slice().sort((a,b)=>a-b);
  const mid = Math.floor(values.length/2);
  return values.length%2 ? values[mid] : (values[mid-1]+values[mid])/2;
};
const lines=["device,positions,kernel,groups,lanes,barriers,repeats,batches,median_us,mad_us"];
assert.deepEqual([...new Set(rows.map(r=>r.length))],lengths);
for (const length of lengths) {
  const subset = rows.filter(r=>r.length===length);
  assert.equal(subset.length,30*names.length);
  const repeats=subset[0].repeats;
  assert.ok(Number.isInteger(repeats) && repeats>=128 && repeats<=8192);
  for (const [i,r] of subset.entries()) {
    assert.equal(r.round,Math.floor(i/names.length));
    assert.equal(r.slot,i%names.length);
    assert.equal(r.name,rotate(names,r.round)[r.slot]);
    assert.equal(r.repeats,repeats);
    assert.ok(Number.isFinite(r.us) && r.us*repeats>=1000);
  }
  for (const name of names) {
    assert.ok(errors[name]>=0 && errors[name]<1e-5);
    const trials=subset.filter(r=>r.name===name);
    const {groups,lanes,barriers}=trials[0];
    const m=median(trials.map(r=>r.us));
    const mad=median(trials.map(r=>Math.abs(r.us-m)));
    lines.push([vendor,length,name,groups,lanes,barriers,repeats,trials.length,m.toFixed(5),mad.toFixed(5)].join(","));
  }
}
writeFileSync("artifacts/"+prefix+"-"+vendor+".csv",lines.join("\n")+"\n");
console.log(info,lines.length-1,"validated medians");
