// Run from the repository root after three sequential impact trials.
import { readFileSync, writeFileSync } from "node:fs";
import { series } from "./impact-series.mjs";

const reports=[1,2,3].map(session=>
  JSON.parse(readFileSync("artifacts/impact-"+session+".json","utf8")));
const result=series(reports);
writeFileSync("artifacts/impact.json",JSON.stringify(result,null,2)+"\n");
function csv(path,rows) {
  const keys=Object.keys(rows[0]);
  const lines=rows.map(row=>keys.map(key=>{
    const value=row[key];
    return typeof value==="number" ? Number(value.toFixed(6)) : value;
  }).join(","));
  writeFileSync(path,[keys.join(","),...lines].join("\n")+"\n");
}
csv("artifacts/impact-sessions.csv",result.sessions.map(row=>({...row,break_even:row.break_even??null})));
csv("artifacts/impact-pairs.csv",result.contrasts);
csv("artifacts/impact-requests.csv",reports.flatMap(r=>r.rows.map(({output_sha,...row})=>row)));
console.table(result.medians);
console.table(result.sessions.filter(r=>r.name==="calibrated"));
console.table(result.contrasts);
