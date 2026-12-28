// Run from the repository root after scripts/build_web.sh.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { bytes, slots, specialize } from "../prompt.mjs";

const original = readFileSync("artifacts/web/gpu/graph.mjs", "utf8");

function build(t, span = "16", split = "1", profile = "auto") {
  const dir = mkdtempSync(join(tmpdir(), "prefill-"));
  t.after(() => rmSync(dir, {recursive:true,force:true}));
  execFileSync(process.execPath, ["research/prefill/build.mjs",dir], {
    env: { ...process.env, SPAN:span, SPLIT:split, PREFILL_PROFILE:profile }, stdio:"pipe",
  });
  return dir;
}

test("fixed dimensions fit the arena, fail closed on unknown shapes or source drift", t => {
  assert.equal(bytes, 649232);
  assert.equal(slots, 16);
  assert.ok(bytes <= 786432);
  assert.ok(16 * 16 * 130 <= 151669);
  assert.throws(() => build(t,"17"), /Invalid shape/);
  assert.throws(() => build(t,"16","2"), /Invalid split/);
  assert.throws(() => specialize("abc","c1","d"), /Expected one/);
  assert.throws(() => specialize("ccc","c","d"), /Expected one/);
});

test("separate output, whole row tiles, precise tail and stripe dispatch counts", async t => {
  const path = build(t);
  const { graph } = await import(pathToFileURL(join(path,"gpu","graph.mjs")));
  assert.equal(readFileSync("artifacts/web/gpu/graph.mjs","utf8"),original);
  globalThis.GPUShaderStage = { COMPUTE:4 };
  t.after(() => { delete globalThis.GPUShaderStage; });
  for (const architecture of ["xe-lpg","blackwell"]) {
    const device = {
      adapterInfo: {architecture},
      createBindGroupLayout() {}, createPipelineLayout() {},
      createShaderModule({code}) {return {panel:code.includes("fn panel(")};},
      async createComputePipelineAsync({compute}) {return compute;},
    };
    const plan = await graph(device,"",true);
    const tables = {layers:Array.from({length:28},()=>[])};
    for (const count of [1,2,3,4,5,14,15,16]) {
      const stats = {dispatches:0, heads:0, blocks:0};
      let op;
      const pass = {
        setBindGroup() {},
        setPipeline(input) {op=input;},
        dispatchWorkgroups(x,y,z) {
          if (op.module.panel && op.entryPoint==="product") {
            const {ROWS,LANES} = op.constants;
            assert.equal(LANES,architecture==="xe-lpg" ? 1 : 4);
            assert.equal(x*y*128,ROWS*LANES);
            assert.equal(z,Math.ceil(count/4));
          } else if (op.entryPoint==="advance") assert.equal(z,1);
          else assert.equal(z,count);
        },
      };
      plan.record(pass,tables,false,stats,1,count);
      assert.equal(stats.blocks,count*196);
      assert.equal(stats.dispatches,count===1 ? 366 : 338);
      assert.equal(stats.heads,0);
    }
    for (const length of [1,32,33,128,129,511]) {
      let op;
      const pass = {
        setBindGroup() {}, setPipeline(p){op=p;},
        dispatchWorkgroups(x,y,z) {
          if(op.entryPoint==="attention") assert.deepEqual([x,y,z],[16,Math.ceil(length/32),1]);
        },
      };
      const stats={dispatches:0,heads:0,blocks:0};
      plan.record(pass,tables,true,stats,length);
      assert.deepEqual(stats,{dispatches:370,heads:1,blocks:196});
    }
  }
});

test("the four-lane experiment changes only opted-in INT8 projections", async t => {
  globalThis.GPUShaderStage = { COMPUTE:4 };
  t.after(() => { delete globalThis.GPUShaderStage; });
  assert.throws(() => build(t,"16","1","unknown"), /Invalid profile/);
  assert.throws(() => build(t,"1","0","four"), /requires the lab graph/);
  for (const profile of ["auto","four"]) {
    const path = build(t,"16","1",profile);
    const {graph} = await import(pathToFileURL(join(path,"gpu","graph.mjs")));
    for (const integer of [true,false]) {
      const products = [];
      const device = {
        adapterInfo: {architecture:"adreno-8xx"},
        createBindGroupLayout() {}, createPipelineLayout() {},
        createShaderModule({code}) {return {panel:code.includes("fn panel(")};},
        async createComputePipelineAsync({compute}) {return compute;},
      };
      const plan = await graph(device,"",integer);
      let op;
      const pass = {
        setBindGroup() {}, setPipeline(p){op=p;},
        dispatchWorkgroups(x,y) {
          if (op.entryPoint !== "product") return;
          const {LANES,MODE,ROWS} = op.constants;
          const lanes = integer && (profile==="four" || op.module.panel) ? 4 : 16;
          assert.equal(LANES,lanes);
          if (MODE === 2) assert.ok(x*y*128 >= ROWS*LANES);
          else assert.equal(x*y*128,ROWS*LANES);
          products.push(MODE);
        },
      };
      const tables = {layers:[[]]};
      const stats = {dispatches:0, heads:0, blocks:0};
      if (integer) plan.record(pass,tables,false,stats,1,16);
      plan.record(pass,tables,true,stats,128);
      assert.deepEqual(products,integer ? [0,1,3,1,0,1,3,1,2] : [0,1,3,1,2]);
    }
  }
});
