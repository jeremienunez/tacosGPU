// Lab only. Adapt a known, externally built reference in memory.
// Do not modify the checkout or claim ownership of the hybrid scheduler.
import {createHash} from "node:crypto";

export const referenceSHA="ac78fac09b77245987fad6dd98f8b6d6c66808041535dba8ef418a874b11e5b8";
export function bridge(bytes) {
  if (createHash("sha256").update(bytes).digest("hex")!==referenceSHA) throw Error("Unknown BitGPU bundle");
  let s=bytes.toString("utf8");
  function replace(from,to) {
    if(s.split(from).length!==2) throw Error("Reference source changed");
    s=s.replace(from,to);
  }
  replace('splitPtq10(codes, scalePush)', 'globalThis.tacosPtq.split(codePush, scalePush, region.len)');
  replace('      codeFinish();\n      scaleFinish();','      if (t.container==="ptq1_0") push.finish();\n      codeFinish();\n      scaleFinish();');
  return Buffer.from(s);
}
