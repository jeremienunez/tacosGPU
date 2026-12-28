import assert from "node:assert/strict";
import test from "node:test";
import { workload } from "../../../web/gpu/tests/workload.mjs";
import { block, reduceSharing } from "../profile/sharing.mjs";

function sample(device="rtx",session=1,input_tokens=384) {
  const plans = ["sbc","bcs","csb","scb","cbs","bsc","sbc","bcs","csb"];
  const output_digest = workload(String(input_tokens)).digest;
  return plans.flatMap((plan,i)=>[...plan].map((c,j)=>{
    const engine = {s:"shared",b:"BitGPU",c:"control"}[c];
    const decode_tps = i<3 ? 5 : {s:120,b:100,c:125}[c];
    return {device,session,input_tokens,round:i+1,order:j+1,engine,
      phase:i===0 ? "first" : i<3 ? "warmup" : "measured",
      output_tokens:128,output_digest,ttft_ms:100,decode_tps,
      elapsed_ms:100+127000/decode_tps};
  }));
}

test("all six measured orders with matched references retain a regression",()=>{
  const rows = sample();
  const out = block(rows,"rtx",1,384);
  assert.equal(out.decode_tps_shared,120);
  assert.ok(Math.abs(out.decode_tps_vs_BitGPU_pct-20)<1e-8);
  assert.ok(Math.abs(out.decode_tps_vs_control_pct+4)<1e-8);
  assert.equal(out.elapsed_ms_vs_BitGPU_wins,6);
  assert.equal(out.elapsed_ms_vs_control_wins,0);
  assert.equal(out.ttft_ms_vs_control_wins,0);
  const timed = rows.filter(r=>r.phase==="measured");
  const permutations = Array.from({length:6},(_,i)=>timed.slice(i*3,i*3+3).map(r=>r.engine).join());
  assert.equal(new Set(permutations).size,6);
});

test("reject a truncated or mixed session, a wrong trace and invalid timings",()=>{
  for (const corrupt of [
    x=>x.pop(), x=>x[10].session++, x=>x[14].engine="BitGPU",
    x=>x[1].output_digest="other", x=>x[3].output_tokens--, x=>x[12].decode_tps=NaN,
    x=>x[6].elapsed_ms=20, x=>x[9].phase="warmup", x=>x[4].order=3,
  ]) {
    const x=sample();
    corrupt(x);
    assert.throws(()=>block(x,"rtx",1,384));
  }
});

test("keep both inputs, three RTX launches and one mobile session separate",()=>{
  const rows = [128,384].flatMap(n=>[sample("oneplus",1,n),
    ...[1,2,3].map(i=>sample("rtx",i,n))].flat());
  const out = reduceSharing(rows);
  assert.deepEqual(out.map(r=>r.elapsed_ms_vs_BitGPU_wins),[18,18,6,6]);
  rows[0].device="rtx";
  assert.throws(()=>reduceSharing(rows));
});
