// Run from the repository root after three sessions for each input length.
import { readFileSync, writeFileSync } from "node:fs";
import assert from "node:assert/strict";
import { sessionStats, aggregate } from "./selection.mjs";

const vendor = process.argv[2];
assert.ok(["intel","nvidia"].includes(vendor),"pass intel or nvidia");
const all=[], summaries=[];
for (const length of [128,384]) {
  const group=[];
  for (const session of [1,2,3]) {
    const file = `artifacts/adaptive-${vendor}-${length}-${session}.json`;
    const rows = JSON.parse(readFileSync(file,"utf8"));
    group.push(...sessionStats(rows,vendor,length,session));
  }
  all.push(...group);
  summaries.push(...aggregate(group));
}
writeFileSync("artifacts/selection-"+vendor+".json",JSON.stringify({sessions:all,summaries},null,2)+"\n");
console.table(summaries.map(r=>({input:r.input,path:r.name,shared:r.shared_steps,
  ttft_ms:r.ttft_ms.toFixed(1),decode_tps:r.decode_tps.toFixed(2),request_ms:r.elapsed_ms.toFixed(1),
  duration_pct:r.duration_pct.toFixed(2),faster_sessions:r.faster_sessions})));
