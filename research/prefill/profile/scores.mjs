// Final rows only. Never infer sequence accuracy from this small corpus.
import assert from "node:assert/strict";

export const vocabulary = 151669;

export function decodeRow(bytes) {
  assert.equal(bytes.length,vocabulary*4);
  const values = new Float32Array(vocabulary);
  for (let i=0;i<values.length;i++) values[i]=bytes.readFloatLE(i*4);
  return values;
}

export function records(bytes, headers) {
  const rows = new Map();
  let start=0;
  for (const header of headers) {
    const [,name,mode,n,list] = header.split("\t");
    assert.ok(name && mode==="plain" && !rows.has(name));
    const ids = list.split(" ").map(Number);
    assert.ok(ids.length===Number(n) && ids.length>0 && ids.length<512);
    assert.ok(ids.every(id => Number.isInteger(id) && id>=0 && id<vocabulary));
    const tag=Buffer.from(header+"\n");
    assert.ok(bytes.subarray(start,start+tag.length).equals(tag),"unexpected reference header");
    start+=tag.length;
    const scores=decodeRow(bytes.subarray(start,start+vocabulary*4));
    start+=vocabulary*4;
    rows.set(name,{ids,scores});
  }
  assert.equal(bytes.length,start,"trailing reference data");
  return rows;
}

// Subtract the largest score in each row before exponentiation. Compute
// KL from log probabilities so even an underflowing tail stays finite.
function top(row) {
  let best=-Infinity, second=-Infinity, id=0;
  for (let i=0;i<row.length;i++) {
    const v=row[i];
    if (!Number.isFinite(v)) throw Error("Nonfinite score");
    if (v>best) {
      second=best;
      best=v;
      id=i;
    } else if (v>second) second=v;
  }
  let sum=0;
  for (const v of row) sum+=Math.exp(v-best);
  return {id,best,margin:best-second,logSum:Math.log(sum)};
}

export function compare(reference, actual) {
  assert.ok(reference.length>1 && reference.length===actual.length);
  const p=top(reference), q=top(actual);
  let kl=0, maximum=0, squared=0;
  for (let i=0;i<reference.length;i++) {
    const a=reference[i]-p.best-p.logSum, b=actual[i]-q.best-q.logSum;
    kl+=Math.exp(a)*(a-b);
    const diff=Math.abs(reference[i]-actual[i]);
    maximum=Math.max(maximum,diff);
    squared+=diff*diff;
  }
  assert.ok(Number.isFinite(kl) && kl>=-1e-10);
  return {expected:p.id,actual:q.id,match:p.id===q.id,margin:p.margin,actualMargin:q.margin,
    kl:Math.max(0,kl),maximum,rmse:Math.sqrt(squared/actual.length)};
}
