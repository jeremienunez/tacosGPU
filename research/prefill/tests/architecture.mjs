// Exercise the generated graph without a WebGPU implementation or model.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

const intel = {vendor:"intel",architecture:"xe-lpg",isFallbackAdapter:false};
const adreno = {vendor:"qualcomm",architecture:"adreno-8xx",isFallbackAdapter:false};
const nvidia = {vendor:"nvidia",architecture:"blackwell",isFallbackAdapter:false};

function build(t, flags={}) {
  const dir = mkdtempSync(join(tmpdir(),"architecture-"));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const env = {...process.env,SPAN:"16",SPLIT:"1",PREFILL_PROFILE:"auto",
    SHARE_KV:"architecture",FUSE_PACK:"0",ATTENTION_SYNC:"original",...flags};
  if (flags.SHARE_KV===null) delete env.SHARE_KV;
  execFileSync(process.execPath,["research/prefill/build.mjs",dir],{env,stdio:"pipe"});
  return join(dir,"gpu","graph.mjs");
}

async function load(t, flags) {
  globalThis.GPUShaderStage = {COMPUTE:4};
  t.after(()=>{delete globalThis.GPUShaderStage;});
  const { graph } = await import(pathToFileURL(build(t,flags)));
  return graph;
}

async function create(graph, info, {integer=true,fail=""}={}) {
  let built = false, scopes = 0, optional = 0;
  const device = {
    get adapterInfo() {
      assert.equal(built,false,"adapter lookup after graph creation");
      return info;
    },
    createBindGroupLayout(){}, createPipelineLayout(){},
    pushErrorScope(type){assert.equal(type,"validation");scopes++;},
    async popErrorScope(){scopes--;return fail==="scope" ? Error("validation") : null;},
    createShaderModule({code}) {return {paired:code.includes("let out0=")};},
    async createComputePipelineAsync({compute}) {
      if (compute.module.paired) {
        optional++;
        assert.equal(compute.entryPoint,"attention");
        assert.equal(scopes,1);
        if (fail==="reject") throw Error("unsupported");
      } else if (fail==="required") throw Error("required");
      return compute;
    },
  };
  const ops = await graph(device,"standard",integer);
  built = true;
  assert.equal(ops.tune,undefined);
  assert.equal(scopes,0);
  return {ops,optional};
}

function step(ops,stats,length,score=true,count=1) {
  let op;
  const attention = [], lanes = new Set();
  const pass = {
    setBindGroup(){},
    setPipeline(kernel){op=kernel;},
    dispatchWorkgroups(x,y,z=1) {
      if (op.entryPoint==="attention") attention.push([x,y,z,op.module.paired]);
      if (op.entryPoint==="product") lanes.add(op.constants.LANES);
    },
  };
  ops.record(pass,{layers:Array.from({length:28},()=>[])},score,stats,length,count);
  assert.equal(attention.length,28);
  assert.ok(attention.every(a=>a.join()===attention[0].join()));
  assert.equal(lanes.size,1);
  return [...attention[0],...lanes];
}
const fresh = () => ({dispatches:0,blocks:0,heads:0});

test("architecture is opt-in and requires the original split graph",t=>{
  for (const flags of [{FUSE_PACK:"1"},{SPLIT:"0"},{ATTENTION_SYNC:"scratch"},{ATTENTION_SYNC:"recycle"}]) {
    assert.throws(()=>build(t,flags),/Invalid adaptive/);
  }
  for (const SHARE_KV of [null,"0","1","auto","calibrate","architecture"]) {
    const source = readFileSync(build(t,{SHARE_KV}),"utf8");
    assert.equal(source.includes("shareByArchitecture("),SHARE_KV==="architecture");
  }
});

test("paired INT8 decoding covers every length without changing prompt or projection lanes",async t=>{
  const graph = await load(t);
  for (const [info,prompt,decode] of [[intel,1,4],[adreno,4,16]]) {
    const {ops,optional} = await create(graph,info);
    assert.equal(optional,1);
    const stats = fresh();
    assert.deepEqual(step(ops,stats,1,false,16),[16,1,16,false,prompt]);
    assert.deepEqual(step(ops,stats,33,false),[16,2,1,false,decode]);
    assert.equal(stats.sharedSteps,undefined);
    for(let n=1;n<=511;n++) {
      assert.deepEqual(step(ops,stats,n),[8,Math.ceil(n/32),1,true,decode]);
    }
    assert.equal(stats.sharedSteps,511);
    assert.equal(stats.attentionMode,"architecture");
    assert.ok(stats.extraPipelineMs>=0);
    const next = fresh();
    step(ops,next,15);
    assert.equal(next.sharedSteps,1);
    assert.equal(next.extraPipelineMs,stats.extraPipelineMs);
  }
});

test("the four-lane profile remains an independent build choice",async t=>{
  const graph = await load(t,{PREFILL_PROFILE:"four"});
  for(const [info,paired] of [[adreno,true],[nvidia,false]]) {
    const {ops} = await create(graph,info);
    const stats = fresh();
    assert.deepEqual(step(ops,stats,1,false,16),[16,1,16,false,4]);
    assert.deepEqual(step(ops,stats,384),[paired?8:16,12,1,paired,4]);
    assert.equal(stats.sharedSteps,Number(paired));
  }
});

test("Blackwell, unknown, incomplete and software adapters skip compilation",async t=>{
  const graph = await load(t);
  for (const info of [nvidia,undefined,{}, {...intel,vendor:"nvidia"},
    {...intel,architecture:"xe-hpg"}, {...adreno,architecture:"adreno-7xx"},
    {...adreno,vendor:""}, {...adreno,architecture:"adreno-840"},
    {...adreno,isFallbackAdapter:undefined}, {...intel,isFallbackAdapter:true},
    {...adreno,isFallbackAdapter:true}]) {
    const {ops,optional} = await create(graph,info);
    assert.equal(optional,0);
    const stats = fresh();
    assert.deepEqual(step(ops,stats,511).slice(0,4),[16,16,1,false]);
    assert.equal(stats.sharedSteps,0);
    assert.equal(stats.attentionMode,"original");
    assert.equal(stats.extraPipelineMs,0);
  }
});

test("fallback is limited to the optional pipeline and F32 bypasses selection",async t=>{
  const graph = await load(t);
  for(const fail of ["reject","scope"]) {
    const {ops,optional} = await create(graph,adreno,{fail});
    assert.equal(optional,1);
    const stats = fresh();
    assert.deepEqual(step(ops,stats,511),[16,16,1,false,16]);
    assert.equal(stats.sharedSteps,0);
    assert.equal(stats.attentionMode,"unavailable");
  }
  await assert.rejects(create(graph,intel,{fail:"required"}),/required/);
  const {ops,optional} = await create(graph,adreno,{integer:false});
  assert.equal(optional,0);
  const stats = fresh();
  assert.deepEqual(step(ops,stats,511),[16,1,1,false,16]);
  assert.equal(stats.attentionMode,undefined);
});
