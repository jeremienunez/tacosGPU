import assert from "node:assert/strict";
import { summarize } from "./impact.mjs";

// Compare the measured policy against each reference at the same
// position in the sequence of rounds. Equal paths act as noise checks.
export function series(reports) {
  assert.deepEqual(reports.map(r=>r.session),[1,2,3]);
  const {info,hashes}=reports[0];
  assert.ok(hashes && Object.keys(hashes).length===9);
  assert.ok(Object.values(hashes).every(v=>/^[a-f0-9]{64}$/.test(v)));
  const sessions=[], contrasts=[];
  for (const report of reports) {
    assert.deepEqual(report.info,info);
    assert.deepEqual(report.hashes,hashes);
    const stats=summarize(report);
    sessions.push(...stats);
    const rowsFor=name=>report.rows.filter(r=>r.phase==="measured" && r.name===name);
    const tuned=rowsFor("calibrated");
    for (const reference of stats.filter(r=>r.name!=="calibrated")) {
      const control=rowsFor(reference.name);
      const delta=metric=>tuned.map((r,i)=>metric(control[i])-metric(r));
      const saved=delta(r=>r.elapsed_ms);
      const median=values=>{
        const sorted=values.slice().sort((x,y)=>x-y);
        return (sorted[3]+sorted[4])/2;
      };
      const saved_ms=median(saved);
      const same_path=tuned[0].shared_steps===reference.shared_steps;
      contrasts.push({
        session:report.session,reference:reference.name,same_path,saved_ms,
        saved_mad_ms:median(saved.map(x=>Math.abs(x-saved_ms))),
        wins:saved.filter(t=>t>0).length,
        saved_ttft_ms:median(delta(r=>r.ttft_ms)),
        saved_decode_ms:median(delta(r=>127000/r.decode_tps)),
      });
    }
  }
  const medians=sessions.slice(0,4).map(({name})=>{
    const group=sessions.filter(r=>r.name===name);
    const stats={name};
    for (const key of ["ttft_ms","decode_tps","elapsed_ms","decode_pct","duration_pct","saved_ms"]) {
      stats[key]=group.map(r=>r[key]).sort((a,b)=>a-b)[1];
    }
    stats.wins=group.reduce((n,r)=>n+r.wins,0);
    return stats;
  });
  return {info,hashes,sessions,contrasts,medians};
}
