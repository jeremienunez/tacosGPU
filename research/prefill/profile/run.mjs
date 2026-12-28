// Entry point for the physical first-pass timing experiment. browser.mjs
// controls the context, kernels.mjs defines the controls and time.mjs
// records the raw pass timestamps. Never extrapolate this to model tok/s.
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { withGpu } from "./browser.mjs";
import { elapsedUs, kernel, names, rotate } from "./kernels.mjs";
import { sweep } from "./lengths.mjs";
import { measure } from "./time.mjs";
import { between, specialize } from "../prompt.mjs";
import { checkAttention } from "../tests/attention.mjs";

const read = file => readFileSync(new URL(file,import.meta.url),"utf8");
const lab = name => read("../"+name);
const state = read("../../../web/gpu/state.wgsl");
const old = between(state,"var<workgroup> scores","var<workgroup> indices");
const {lengths,prefix} = sweep(process.argv[2]);
const rounds = Array.from({length:30},(_,i) => rotate(names,i));
const specs = names.map(name => kernel(lab,name));
const report = await withGpu(new Map(),async (page,info) => {
  assert.ok(info.timestamps,"timestamp-query required for profiling");
  await page.context().setOffline(true);
  const errors = {};
  for (const spec of specs) {
    const result = await checkAttention(page,false,spec);
    assert.equal(result.vendor,info.vendor);
    errors[spec.name] = result.worst;
  }
  const kernels = specs.map(({name,groups,source}) => ({
    name, groups, code:specialize(state,old,source),
  }));
  const samples = await page.evaluate(measure,{kernels,vendor:info.vendor,lengths,rounds});
  assert.equal(samples.length, lengths.length*rounds.length*names.length);
  const rows = samples.map(({name,length,slot,round,repeats,begin,end}) => {
    assert.equal(rounds[round][slot],name);
    assert.ok(lengths.includes(length));
    const {groups,lanes,barriers} = specs.find(s=>s.name===name);
    const us = elapsedUs(BigInt(begin),BigInt(end),repeats);
    assert.ok(us*repeats>=1000, "timestamp interval below 1 ms");
    return {name,length,groups:groups*Math.ceil(length/32),lanes,barriers,round,slot,repeats,us};
  });
  return {info,errors,rows};
});
mkdirSync("artifacts",{recursive:true});
writeFileSync("artifacts/"+prefix+"-"+report.info.vendor+".json",JSON.stringify(report)+"\n");
console.log(report.info,report.rows.length,"timed batches");
