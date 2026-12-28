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

function build(t, span = "16", split = "1", profile = "auto", flags = {}) {
  const dir = mkdtempSync(join(tmpdir(), "prefill-"));
  t.after(() => rmSync(dir, {recursive:true,force:true}));
  execFileSync(process.execPath, ["research/prefill/build.mjs",dir], {
    env: { ...process.env, SPAN:span, SPLIT:split, PREFILL_PROFILE:profile, FUSE_PACK:"0", SHARE_KV:"0", ATTENTION_SYNC:"original", ...flags }, stdio:"pipe",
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

test("packing and KV sharing are independent and limited to the split INT8 path", async t => {
  globalThis.GPUShaderStage = { COMPUTE:4 };
  t.after(() => { delete globalThis.GPUShaderStage; });
  for (const key of ["FUSE_PACK", "SHARE_KV"]) {
    assert.throws(() => build(t,"16","1","auto",{[key]:"yes"}), /Invalid/);
    assert.throws(() => build(t,"16","0","auto",{[key]:"1"}), /require split attention/);
  }
  for (const profile of ["auto", "four"]) {
    for (const shared of [0,1]) for (const fused of [0,1]) {
      const flags = {SHARE_KV:String(shared), FUSE_PACK:String(fused)};
      const dir = build(t,"16","1",profile,flags);
      const {graph} = await import(pathToFileURL(join(dir,"gpu","graph.mjs")));
      const device = {
        adapterInfo:{architecture:profile === "four" ? "adreno-8xx" : "blackwell"},
        createBindGroupLayout() {}, createPipelineLayout() {},
        createShaderModule({code}) {return {code};},
        async createComputePipelineAsync({compute}) {return compute;},
      };
      for (const integer of [true,false]) {
        const plan = await graph(device,"unmodified",integer);
        for (const count of [1,3,16]) {
          const score = count === 1;
          const calls = [];
          let op;
          const pass = {
            setBindGroup() {},
            setPipeline(kernel) {op=kernel;},
            dispatchWorkgroups(x,y,z=1) {calls.push([op.entryPoint,x,y,z,op.module.code]);},
          };
          const stats={dispatches:0,heads:0,blocks:0};
          plan.record(pass,{layers:Array.from({length:28},()=>[])},score,stats,129,count);
          const split = score && integer;
          const attn = calls.filter(c => c[0] === "attention");
          assert.equal(attn.length,28);
          for (const [,x,y,z,code] of attn) {
            assert.equal(x,split && shared ? 8 : 16);
            assert.equal(y,split ? 5 : 1);
            assert.equal(z,integer ? count : 1);
            if (!integer) assert.equal(code,"unmodified");
          }
          assert.equal(stats.dispatches,score ? (integer ? 370-28*fused : 342) : 338);
          assert.equal(stats.dispatches,calls.length);
          assert.equal(calls.filter(c=>c[0]==="combine").length,split ? 28 : 0);
          const packed = calls.filter(c=>c[0]==="quantize");
          assert.equal(packed.length,integer ? 112 + Number(score) - (score ? 28*fused : 0) : 0);
          for (let i=0;i<calls.length;i++) if (calls[i][0]==="combine") {
            assert.equal(calls[i][1],16);
            assert.equal(calls[i+1][0],fused ? "product" : "quantize");
          }
        }
      }
    }
  }
});

test("sync controls preserve the original worker and reject mixed experiments", t => {
  const base = build(t);
  const automatic = build(t, "16", "1", "auto", { ATTENTION_SYNC:"original" });
  const shader = path => readFileSync(join(path,"gpu","graph.mjs"),"utf8");
  assert.equal(shader(base),shader(automatic));
  for (const flags of [{ATTENTION_SYNC:"twin"},{ATTENTION_SYNC:"other"},
    {ATTENTION_SYNC:"scratch",SHARE_KV:"1"},{ATTENTION_SYNC:"recycle",FUSE_PACK:"1"}]) {
    assert.throws(() => build(t,"16","1","auto",flags), /Invalid sync/);
  }
  assert.throws(() => build(t,"16","0","auto",{ATTENTION_SYNC:"recycle"}), /Invalid sync/);
  for (const name of ["scratch","recycle"]) {
    assert.notEqual(shader(build(t,"16","1","auto",{ATTENTION_SYNC:name})),shader(base));
  }
});
