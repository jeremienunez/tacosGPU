import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { kernel, rotate, names, elapsedUs } from "../profile/kernels.mjs";
import { compare, records, vocabulary } from "../profile/scores.mjs";
import { sweep, checks } from "../profile/lengths.mjs";
import { attentionSource } from "../variants.mjs";

const lab = name => readFileSync(new URL("../" + name, import.meta.url), "utf8");

test("isolate one barrier, preserve the reduction and keep heads independent", () => {
  const specs = names.map(name => kernel(lab, name));
  assert.deepEqual(specs.map(k => [k.groups, k.lanes, k.barriers]),
    [[16,128,4], [16,128,4], [16,128,3], [8,256,3], [8,128,3]]);
  assert.equal(specs[0].source,attentionSource(lab,false,false));
  assert.equal(specs[4].source,attentionSource(lab,true,false));
  const combine = specs.map(k => k.source.split("fn combine(")[1]);
  assert.ok(combine.every(s => s && s === combine[0]));
  const strip = s => s.replaceAll("workgroupBarrier();","").replaceAll(/\s/g,"");
  assert.equal(strip(specs[1].source),strip(specs[2].source));
  assert.throws(() => kernel(lab,"other"),/Unknown/);
  assert.throws(() => kernel(() => "", "original"), /boundary/);
});

test("rotation covers every slot and timestamp subtraction stays in bigint", () => {
  for (let i=0;i<names.length;i++) {
    const order = names.map((_,j) => rotate(names,j)[i]);
    assert.deepEqual(order.sort(),names.slice().sort());
  }
  const base = 1n << 61n;
  assert.equal(elapsedUs(base,base+12003n,3),4.001);
  for (const [end,n] of [[base,1],[base-1n,1],[base+1n,0],[base+1n,1.5],[base*2n,1]]) {
    assert.throws(() => elapsedUs(base,end,n),/Invalid/);
  }
});

test("reference format rejects truncation, duplicate or wrong headers and extra bytes", () => {
  const line = "tokens\tcase\tplain\t1\t1";
  const bytes = Buffer.concat([Buffer.from(line+"\n"), Buffer.alloc(vocabulary*4)]);
  bytes.writeFloatLE(-2.5,bytes.length-4);
  const row=records(bytes,[line]).get("case");
  assert.equal(row.scores.at(-1),-2.5);
  assert.deepEqual(row.ids,[1]);
  assert.throws(() => records(bytes.subarray(0,-1),[line]));
  assert.throws(() => records(bytes,[line,line]));
  assert.throws(() => records(bytes,[line.replace("case","other")]));
  assert.throws(() => records(Buffer.concat([bytes,Buffer.from([1])]),[line]));
});

test("stable KL, ties, winner margins and outliers include every score", () => {
  const eq=compare([0,1,1],[0,1,1]);
  assert.equal(eq.expected,1);
  assert.equal(eq.margin,0);
  assert.equal(eq.kl,0);
  assert.equal(compare([0,1,2],[999,1000,1001]).kl,0);
  const diff=compare([0,0],[0,Math.log(3)]);
  assert.equal(diff.match,false);
  assert.ok(Math.abs(diff.kl - Math.log(4/3)/2)<1e-12);
  assert.equal(compare([1000,-1000],[-1000,1000]).kl,2000);
  const last=compare([8,1,0],[8,1,-7]);
  assert.equal(last.maximum,7);
  assert.equal(last.margin,7);
  assert.ok(last.kl>0 && last.rmse>0);
  for(const bad of [[],[1],[1,2,3],[1,NaN],[Infinity,0]]) {
    assert.throws(()=>compare([1,2],bad));
    assert.throws(()=>compare(bad,[1,2]));
  }
});

test("every measured length is numerically tested, including both sides of stripe boundaries", () => {
  const full = sweep(), tail = sweep("--tail");
  assert.notEqual(full.prefix,tail.prefix);
  assert.throws(() => sweep("--quick"),/sweep/);
  assert.deepEqual(tail.lengths.filter(n=>full.lengths.includes(n)),[448,480,511]);
  for (const n of [...full.lengths,...tail.lengths]) {
    assert.ok(n>=1 && n<=512 && checks.includes(n));
  }
  for (const n of [447,448,449,479,480,481,511,512]) assert.ok(tail.lengths.includes(n));
});
