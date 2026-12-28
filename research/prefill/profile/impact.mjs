// Paired validation and analysis for a single resident Intel graph.
import assert from "node:assert/strict";
import { workload } from "../../../web/gpu/tests/workload.mjs";

const names = ["original", "calibrated", "shared", "fixed481"];
const digest = workload("384").digest;
const finite = n => Number.isFinite(n) && n > 0;
const median = values => {
  const x = values.slice().sort((a,b) => a-b);
  return (x[Math.floor((x.length-1)/2)] + x[Math.floor(x.length/2)]) / 2;
};

export function schedule(session) {
  assert.ok([1,2,3].includes(session));
  // Williams design. Each ordered pair occurs once per block inside
  // a round, and each variant occupies every position once per block.
  return Array.from({length:10}, (_,i) => [0,1,3,2].map((offset,j) => ({
    session, round:i+1, order:j+1,
    phase:i===0 ? "first" : i===1 ? "warmup" : "measured",
    name:names[(offset+i+session-1)%4],
  }))).flat();
}

export function sharedSteps(name,threshold) {
  assert.ok(names.includes(name));
  if (name==="original") return 0;
  if (name==="shared") return 128;
  if (name==="fixed481") return 31;
  return threshold===null ? 0 : Math.min(128,512-threshold);
}

export function summarize({session,info,load_ms,pipeline_ms,calibration,rows}) {
  assert.equal(info.vendor,"intel");
  assert.equal(info.architecture,"xe-lpg");
  assert.ok(typeof info.browser==="string" && info.browser.length);
  const {threshold,reason,elapsedMs} = calibration;
  assert.ok(threshold===null || [497,505,...Array.from({length:16},(_,i)=>1+32*i)].includes(threshold));
  assert.ok(threshold===null ? ["original","inconclusive","invalid","budget"].includes(reason) : reason==="shared");
  assert.ok([load_ms,elapsedMs].every(finite) && Number.isFinite(pipeline_ms) && pipeline_ms>=0);
  assert.ok(load_ms>=elapsedMs+pipeline_ms);
  const plan=schedule(session);
  assert.equal(rows.length,plan.length);
  const samples = Object.fromEntries(names.map(name=>[name,[]]));
  for (const [i,r] of rows.entries()) {
    for (const [k,v] of Object.entries(plan[i])) assert.equal(r[k],v);
    assert.equal(r.output_sha,digest);
    assert.equal(r.shared_steps,sharedSteps(r.name,threshold));
    assert.ok([r.ttft_ms,r.decode_tps,r.elapsed_ms].every(finite));
    assert.ok(r.elapsed_ms+1e-6>=r.ttft_ms+127000/r.decode_tps);
    if (r.phase==="measured") samples[r.name].push(r);
  }
  return names.map(name=>{
    const current=samples[name];
    const stats={session,name,threshold,reason,shared_steps:current[0].shared_steps,
      load_ms,pipeline_ms,calibration_ms:elapsedMs};
    for (const metric of ["ttft_ms","decode_tps","elapsed_ms"]) {
      stats[metric]=median(current.map(r=>r[metric]));
    }
    const deltas=current.map((r,i)=>samples.original[i].elapsed_ms-r.elapsed_ms);
    stats.saved_ms=median(deltas);
    stats.saved_mad_ms=median(deltas.map(x=>Math.abs(x-stats.saved_ms)));
    stats.wins=deltas.filter(x=>x>0).length;
    stats.decode_pct=median(current.map((r,i)=>100*(r.decode_tps/samples.original[i].decode_tps-1)));
    stats.duration_pct=median(current.map((r,i)=>100*(r.elapsed_ms/samples.original[i].elapsed_ms-1)));
    // A matched dispatch path is a noise control, never a savings claim.
    if (name==="calibrated") {
      const cost=elapsedMs+pipeline_ms;
      stats.break_even=stats.shared_steps>0 && stats.saved_ms>0 ? Math.ceil(cost/stats.saved_ms) : null;
    }
    return stats;
  });
}
