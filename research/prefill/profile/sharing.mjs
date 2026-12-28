// Reduce the two recorded workloads. Compare engines within the same round
// before taking the median across rounds and then across browser launches.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { workload } from "../../../web/gpu/tests/workload.mjs";

const engines = {s:"shared", b:"BitGPU", c:"control"};
const order = ["sbc", "bcs", "csb", "scb", "cbs", "bsc", "sbc", "bcs", "csb"];
const metrics = ["decode_tps", "ttft_ms", "elapsed_ms"];
const median = values => {
  const x = [...values].sort((a,b)=>a-b);
  return (x[Math.floor(x.length/2)] + x[Math.floor((x.length-1)/2)]) / 2;
};

export function block(rows, device, session, input) {
  assert.equal(rows.length,27);
  assert.ok([128,384].includes(input));
  const digest = workload(String(input)).digest;
  for (const [i,r] of rows.entries()) {
    const round = Math.floor(i/3);
    assert.equal(r.device,device);
    assert.equal(r.session,session);
    assert.equal(r.input_tokens,input);
    assert.equal(r.round,round+1);
    assert.equal(r.order,i%3+1);
    assert.equal(r.engine,engines[order[round][i%3]]);
    assert.equal(r.phase,round===0 ? "first" : round<3 ? "warmup" : "measured");
    assert.equal(r.output_tokens,128);
    assert.equal(r.output_digest,digest);
    assert.ok(metrics.every(k=>Number.isFinite(r[k]) && r[k]>0));
    // CSV clocks and rates are rounded to five decimal places.
    assert.ok(r.elapsed_ms+0.001>=r.ttft_ms+127000/r.decode_tps);
  }
  const timed = rows.slice(9);
  const out = {};
  for (const key of metrics) {
    const values = name => timed.filter(r=>r.engine===name).map(r=>r[key]);
    const shared = values("shared");
    out[key+"_shared"] = median(shared);
    for (const ref of ["control","BitGPU"]) {
      const base = values(ref);
      const delta = shared.map((x,i)=>100*(x/base[i]-1));
      out[key+"_"+ref] = median(base);
      out[key+"_vs_"+ref+"_pct"] = median(delta);
      out[key+"_vs_"+ref+"_wins"] = delta.filter(x=>key==="decode_tps" ? x>0 : x<0).length;
    }
  }
  return out;
}

export function reduceSharing(rows) {
  assert.equal(rows.length,216);
  const result = [];
  for (const [device,count] of [["rtx",3],["oneplus",1]]) {
    for (const input of [128,384]) {
      const trials = [];
      for (let session=1;session<=count;session++) {
        const sample = rows.filter(r=>r.device===device && r.session===session && r.input_tokens===input);
        trials.push(block(sample,device,session,input));
      }
      const record = {device,input_tokens:input,sessions:count,pairs:count*6};
      for (const key of Object.keys(trials[0])) {
        const values = trials.map(x=>x[key]);
        record[key] = key.endsWith("_wins") ? values.reduce((a,b)=>a+b,0) : median(values);
      }
      result.push(record);
    }
  }
  return result;
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href===import.meta.url) {
  const file = new URL("sharing-requests.csv",import.meta.url);
  const [header,...lines] = readFileSync(file,"utf8").trim().split(/\r?\n/);
  const keys = header.split(",");
  const strings = new Set(["device","engine","phase","output_digest"]);
  const rows = lines.map(line=>{
    const v = line.split(",");
    assert.equal(v.length,keys.length);
    return Object.fromEntries(keys.map((k,i)=>[k,strings.has(k) ? v[i] : Number(v[i])]));
  });
  console.log(JSON.stringify(reduceSharing(rows),null,2));
}
