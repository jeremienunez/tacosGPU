import test from "node:test";
import assert from "node:assert/strict";
import { schedule, sharedSteps, summarize } from "../profile/impact.mjs";
import { workload } from "../../../web/gpu/tests/workload.mjs";

function trial(threshold=497) {
  return {session:1,info:{vendor:"intel",architecture:"xe-lpg",browser:"test"},
    calibration:{threshold,reason:threshold===null?"inconclusive":"shared",elapsedMs:300},
    pipeline_ms:5,load_ms:1800,rows:schedule(1).map(slot=>({
      ...slot,shared_steps:sharedSteps(slot.name,threshold),output_sha:workload("384").digest,
      ttft_ms:900,decode_tps:110,elapsed_ms:slot.phase==="measured" ?
        2130+slot.round-(slot.name==="calibrated" ? 10 : 0) : 9000,
    }))};
}

test("all three balanced schedules rotate each ordered pair twice",()=>{
  for (const session of [1,2,3]) {
    const rows=schedule(session).filter(s=>s.phase==="measured");
    assert.equal(rows.length,32);
    const pairs = new Map(), slots = new Map();
    for (const [i,r] of rows.entries()) {
      const key=r.order+r.name;
      slots.set(key,(slots.get(key)??0)+1);
      if (r.order!==1) {
        const pair=rows[i-1].name+"/"+r.name;
        pairs.set(pair,(pairs.get(pair)??0)+1);
      }
    }
    assert.equal(pairs.size,12);
    assert.equal(slots.size,16);
    assert.ok([...pairs.values(),...slots.values()].every(v=>v===2));
  }
  assert.throws(()=>schedule(0));
});

test("use paired medians and exclude the first two rounds, include pipeline in cost",()=>{
  const t=trial();
  const out=summarize(t);
  assert.deepEqual(out.map(r=>r.shared_steps),[0,15,128,31]);
  assert.equal(out[1].saved_ms,10);
  assert.equal(out[1].wins,8);
  assert.equal(out[1].elapsed_ms,2126.5);
  assert.equal(out[1].break_even,31);
  assert.equal(sharedSteps("calibrated",505),7);
  assert.equal(sharedSteps("calibrated",1),128);
  const c=t.rows.filter(r=>r.name==="calibrated" && r.phase==="measured");
  c[0].elapsed_ms+=1000;
  assert.equal(summarize(t)[1].saved_ms,10);
  assert.equal(summarize(t)[1].wins,7);
});

test("identical paths and losses have no break-even estimate",()=>{
  const t=trial(null);
  assert.equal(summarize(t)[1].break_even,null);
  const u=trial();
  for (const r of u.rows) if (r.name==="calibrated") r.elapsed_ms+=20;
  assert.equal(summarize(u)[1].break_even,null);
});

test("reject missing rounds, incorrect paths, mixed ordering, bad clocks and divergent output",()=>{
  for (const corrupt of [
    t=>t.rows.pop(), t=>t.rows.reverse(), t=>t.rows[7].output_sha="bad",
    t=>t.rows[9].shared_steps=83, t=>t.rows[10].decode_tps=NaN,
    t=>t.rows[9].elapsed_ms=1, t=>t.calibration.threshold=499, t=>t.load_ms=100,
  ]) {
    const t=trial();
    corrupt(t);
    assert.throws(()=>summarize(t));
  }
});
