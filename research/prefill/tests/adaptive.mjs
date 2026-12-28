import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { join } from "node:path";
import { tmpdir } from "node:os";

function build(t, flags={}) {
  const dir=mkdtempSync(join(tmpdir(),"adaptive-"));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const env={...process.env,SPAN:"16",SPLIT:"1",PREFILL_PROFILE:"auto",
    SHARE_KV:"auto",FUSE_PACK:"0",ATTENTION_SYNC:"original",...flags};
  execFileSync(process.execPath,["research/prefill/build.mjs",dir],{env,stdio:"pipe"});
  return join(dir,"gpu","graph.mjs");
}

const intel={vendor:"intel",architecture:"xe-lpg",isFallbackAdapter:false};
async function create(graph,adapterInfo,integer=true,reject=false) {
  let pipelines=0;
  let scopes=0;
  const device={
    adapterInfo,
    createBindGroupLayout(){}, createPipelineLayout(){},
    createShaderModule({code}) {return {code};},
    pushErrorScope(){scopes++;}, async popErrorScope(){scopes--;return null;},
    async createComputePipelineAsync({compute}) {
      if(compute.entryPoint==="attention") {
        pipelines++;
        if(reject && compute.module.code.includes("let out0=")) throw Error("not supported");
      }
      return compute;
    },
  };
  const plan=await graph(device,"standard",integer);
  assert.equal(scopes,0);
  return {plan,created:()=>pipelines};
}

function step(plan,stats,length,score=true,count=1) {
  const calls=[];
  let op;
  const pass={
    setBindGroup(){},setPipeline(kernel){op=kernel;},
    dispatchWorkgroups(x,y,z=1){
      if(op.entryPoint!=="attention")return;
      calls.push([x,y,z,op.module.code.includes("let out0=")]);
    },
  };
  plan.record(pass,{layers:Array.from({length:28},()=>[])},score,stats,length,count);
  assert.equal(calls.length,28);
  assert.ok(calls.every(c=>c.join()===calls[0].join()));
  return calls[0];
}
const fresh=()=>({dispatches:0,blocks:0,heads:0});
function mock(t) {
  globalThis.GPUShaderStage={COMPUTE:4};
  t.after(()=>{delete globalThis.GPUShaderStage;});
}

test("auto is opt-in and rejects conflicting settings", t=>{
  const code=flags=>readFileSync(build(t,flags),"utf8");
  assert.notEqual(code({}),code({SHARE_KV:"0"}));
  for (const flags of [{FUSE_PACK:"1"},{SPLIT:"0"},{ATTENTION_SYNC:"scratch"}]) {
    assert.throws(()=>build(t,flags),/Invalid adaptive/);
  }
  assert.throws(()=>build(t,{SHARE_KV:"2"}),/Invalid SHARE_KV/);
});

test("Xe-LPG changes the actual first-pass grid only on scored stripe 16",async t=>{
  mock(t);
  const {graph}=await import(pathToFileURL(build(t)));
  const {plan,created}=await create(graph,intel);
  assert.equal(created(),3); // panels, single, paired
  const stats=fresh();
  assert.deepEqual(step(plan,stats,481,false,16),[16,1,16,false]);
  assert.deepEqual(step(plan,stats,481,false),[16,16,1,false]);
  for(const n of [1,32,33,479,480,481,482,511,128]){
    const shared=n>480;
    assert.deepEqual(step(plan,stats,n),[shared?8:16,Math.ceil(n/32),1,shared]);
  }
  assert.equal(stats.sharedSteps,3);
  assert.equal(stats.attentionMode,"adaptive");
  assert.ok(stats.extraPipelineMs>=0);
  assert.equal(created(),3);
  const long=fresh();
  for(let n=384;n<512;n++) step(plan,long,n);
  assert.equal(long.sharedSteps,31);
  assert.equal(long.heads,128);
  assert.equal(long.dispatches,370*128);
  const restarted=fresh();
  step(plan,restarted,15);
  assert.equal(restarted.sharedSteps,0);
  assert.equal(created(),3);
});

test("unknown, software and non-Xe adapters keep the original path, as does F32",async t=>{
  mock(t);
  const {graph}=await import(pathToFileURL(build(t)));
  for (const info of [undefined,{}, {...intel,architecture:"other"},{...intel,vendor:"nvidia"},
    {...intel,isFallbackAdapter:true},{vendor:"intel",architecture:"xe-lpg"}]) {
    const {plan,created}=await create(graph,info);
    const stats=fresh();
    assert.deepEqual(step(plan,stats,511),[16,16,1,false]);
    assert.equal(stats.attentionMode,"original");
    assert.equal(stats.extraPipelineMs,0);
    assert.equal(stats.sharedSteps,0);
    assert.equal(created(),2);
  }
  const {plan,created}=await create(graph,intel,false);
  assert.deepEqual(step(plan,fresh(),511),[16,1,1,false]);
  assert.equal(created(),1);
});

test("optional pipeline failure falls back to original attention on GPU", async t=>{
  mock(t);
  const {graph}=await import(pathToFileURL(build(t)));
  const {plan}=await create(graph,intel,true,true);
  const stats=fresh();
  assert.deepEqual(step(plan,stats,511),[16,16,1,false]);
  assert.equal(stats.attentionMode,"unavailable");
  assert.equal(stats.sharedSteps,0);
});
