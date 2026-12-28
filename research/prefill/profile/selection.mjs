// Reject incomplete rotations. Compare each session with its own fixed
// control before taking the median across the three browser launches.
import assert from "node:assert/strict";
import { workload } from "../../../web/gpu/tests/workload.mjs";

const names = ["control", "shared", "adaptive"];
const median = values => values.slice().sort((a,b) => a-b)[Math.floor(values.length/2)];
const positive = value => Number.isFinite(value) && value > 0;
const change = (a,b) => (a/b-1)*100;

export function sessionStats(rows, vendor, length, session) {
  assert.ok([1,2,3].includes(session) && [128,384].includes(length));
  assert.equal(rows.length,27);
  const digest = workload(String(length)).digest;
  const {chrome,architecture} = rows[0];
  const eligible = vendor==="intel" && architecture==="xe-lpg";
  for (const [index,r] of rows.entries()) {
    const round = Math.floor(index/3)+1;
    const slot = index%3;
    const load = (round-1+slot)%3;
    const name = names[(load+session-1)%3];
    assert.equal(r.name,name);
    assert.equal(r.load_order,load+1);
    assert.equal(r.order,slot+1);
    assert.equal(r.session,session);
    assert.equal(r.round,round);
    assert.equal(r.phase,round===1 ? "first" : round<=4 ? "warmup" : "measured");
    assert.equal(r.vendor,vendor);
    assert.equal(r.chrome,chrome);
    assert.equal(r.architecture,architecture);
    assert.equal(r.input_tokens,length);
    assert.equal(r.output_sha,digest);
    assert.equal(r.dispatches,338*Math.ceil((length-1)/16)+370*128);
    assert.ok([r.load_ms,r.decode_tps,r.ttft_ms,r.elapsed_ms].every(positive));
    assert.ok(r.elapsed_ms >= r.ttft_ms);
    const enabled = eligible && name==="adaptive";
    assert.equal(r.shared_steps,name==="shared" ? 128 : enabled && length===384 ? 31 : 0);
    assert.ok(Number.isFinite(r.extra_pipeline_ms) && r.extra_pipeline_ms>=0);
    if (!enabled) assert.equal(r.extra_pipeline_ms,0);
    assert.equal(r.load_ms,rows[load].load_ms);
    assert.equal(r.extra_pipeline_ms,rows[load].extra_pipeline_ms);
  }
  const stats = names.map(name => {
    const measured = rows.filter(r=>r.phase==="measured" && r.name===name);
    assert.equal(measured.length,5);
    const {load_order,load_ms,extra_pipeline_ms,shared_steps} = measured[0];
    const output = {vendor,architecture,chrome,input:length,session,name,
      load_order,load_ms,extra_pipeline_ms,shared_steps};
    for (const field of ["ttft_ms","decode_tps","elapsed_ms"]) {
      const m = median(measured.map(r=>r[field]));
      output[field]=m;
      output[field+"_mad"]=median(measured.map(r=>Math.abs(r[field]-m)));
    }
    return output;
  });
  return stats.map(row=>({...row,decode_pct:change(row.decode_tps,stats[0].decode_tps),
    duration_pct:change(row.elapsed_ms,stats[0].elapsed_ms)}));
}

export function aggregate(sessions) {
  assert.equal(sessions.length,9);
  return names.map(name=>{
    const group = sessions.filter(r=>r.name===name);
    assert.deepEqual(group.map(r=>r.session),[1,2,3]);
    const {vendor,architecture,chrome,input,shared_steps}=group[0];
    assert.ok(group.every(r=>r.vendor===vendor && r.architecture===architecture &&
      r.chrome===chrome && r.input===input && r.shared_steps===shared_steps));
    const summary={vendor,architecture,chrome,input,name,shared_steps};
    for (const key of ["load_ms","extra_pipeline_ms","ttft_ms","decode_tps",
      "elapsed_ms","decode_pct","duration_pct"]) summary[key]=median(group.map(r=>r[key]));
    return {...summary,faster_sessions:group.filter(r=>r.duration_pct<0).length};
  });
}
