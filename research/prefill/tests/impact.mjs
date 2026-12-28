import test from "node:test";
import assert from "node:assert/strict";
import { schedule, sharedSteps, summarize } from "../profile/impact.mjs";
import { workload } from "../../../web/gpu/tests/workload.mjs";
import { series } from "../profile/impact-series.mjs";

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

function reports() {
  const hashes=Object.fromEntries(Array.from({length:9},(_,i)=>["file"+i,"a".repeat(64)]));
  return [1,2,3].map(session=>{
    const t=trial(session===2?null:497);
    const rows=schedule(session).map(slot=>({
      ...t.rows.find(r=>r.round===slot.round && r.name===slot.name),...slot,
    }));
    return {...t,session,rows,hashes:{...hashes}};
  });
}

test("retain every launch and flag noise controls even if nominally faster",()=>{
  const result=series(reports());
  assert.equal(result.sessions.length,12);
  assert.equal(result.contrasts.length,9);
  const control=result.contrasts.find(r=>r.session===2 && r.reference==="original");
  assert.equal(control.same_path,true);
  assert.equal(control.saved_ms,10);
  assert.equal(control.saved_decode_ms,0);
  assert.equal(result.sessions.find(r=>r.session===2 && r.name==="calibrated").break_even,null);
  assert.equal(result.medians.find(r=>r.name==="calibrated").wins,24);
});

test("do not pool missing or duplicate launches, mixed browsers or different worker files",()=>{
  for (const change of [
    a=>a.pop(), a=>a[1]=a[0], a=>a[2].info.browser="other",
    a=>a[0].hashes.file1="b".repeat(64), a=>a.forEach(r=>delete r.hashes),
  ]) {
    const a=reports();
    change(a);
    assert.throws(()=>series(a));
  }
});
