// Exercise the generated INT8 worker graph and buffer cleanup without a GPU.
import assert from "node:assert/strict";
import { test } from "node:test";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

function build(t, flags={}) {
  const dir=mkdtempSync(join(tmpdir(),"calibrate-"));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const env={...process.env,SPAN:"16",SPLIT:"1",PREFILL_PROFILE:"auto",
    SHARE_KV:"calibrate",FUSE_PACK:"0",ATTENTION_SYNC:"original",...flags};
  execFileSync(process.execPath,["research/prefill/build.mjs",dir],{env,stdio:"pipe"});
  return file=>join(dir,"gpu",file+".mjs");
}

test("only the calibrated build tunes after upload and before the first request", t=>{
  for (const flags of [{FUSE_PACK:"1"},{SPLIT:"0"},{ATTENTION_SYNC:"recycle"}]) {
    assert.throws(()=>build(t,flags),/Invalid adaptive/);
  }
  for(const SHARE_KV of ["0","1","auto","calibrate"]) {
    const file=build(t,{SHARE_KV});
    const runtime=readFileSync(file("generation"),"utf8");
    const tables=readFileSync(file("tables"),"utf8");
    const tuning=SHARE_KV==="calibrate";
    assert.equal(tables.includes("allocate(28 * layerKV, rw)"),tuning);
    assert.equal(runtime.includes("ops.tune("),tuning);
    if(tuning) {
      const i=runtime.indexOf("ops.tune(");
      assert.ok(i>runtime.indexOf("memory.install(") && i<runtime.indexOf("reset() {"));
    }
  }
});

async function mock(t, info, failure=false) {
  const file=build(t,{PREFILL_PROFILE:"four"});
  const {graph}=await import(pathToFileURL(file("graph")));
  const memory={state:{},kv:{}},bind={};
  const tables={layers:[[bind,{}, {}, {}]]};
  const clears=[],samples=[];
  let clock=0,position=0;
  t.mock.method(performance,"now",()=>clock);
  globalThis.GPUShaderStage={COMPUTE:4};
  t.after(()=>{delete globalThis.GPUShaderStage;});
  const device={
    adapterInfo:info,
    createBindGroupLayout(){}, createPipelineLayout(){},
    createShaderModule({code}) {return {code};},
    async createComputePipelineAsync({compute}) {return compute;},
    pushErrorScope(){}, async popErrorScope(){return null;},
    createCommandEncoder() {
      const cmd={count:0};
      return {
        beginComputePass() {
          return {
            setBindGroup(i,g) {assert.equal(i,0);assert.equal(g,bind);},
            setPipeline(op) {
              assert.equal(op.entryPoint,"attention");
              cmd.shared=op.module.code.includes("let out0=");
            },
            dispatchWorkgroups(x,y) {
              assert.equal(x,cmd.shared?8:16);
              cmd.stripes=y;
              cmd.count++;
            },
            end(){},
          };
        },
        clearBuffer(...args){clears.push(args);},
        finish(){return cmd;},
      };
    },
    queue:{
      writeBuffer(buffer,offset,data,start,count){
        if (buffer===memory.kv) {
          assert.equal(data.byteLength,4194304);
          assert.equal(offset,0);
        } else if (offset===0) {
          assert.equal(data[1],0);
          position=data[0]+1;
        } else {
          assert.equal(offset,34824);
          assert.equal(count,2048);
        }
      },
      submit([cmd]){
        if(!cmd.count)return;
        if(failure)throw Error("lost");
        assert.equal(cmd.stripes,Math.ceil(position/32));
        assert.ok(cmd.count<=512);
        samples.push(cmd);
        clock+=cmd.count*(cmd.shared?(position>=417?0.035:0.065):0.05);
      },
      async onSubmittedWorkDone(){},
    },
  };
  const ops=await graph(device,"",true);
  const tune=()=>ops.tune(memory,tables,async f=>f());
  function step(length) {
    const stats={dispatches:0,heads:0,blocks:0};
    let op,grid;
    const pass={
      setBindGroup(){},setPipeline(p){op=p;},
      dispatchWorkgroups(x,y) {if(op.entryPoint==="attention")grid=[x,y];},
    };
    ops.record(pass,tables,true,stats,length);
    return {stats,grid};
  }
  return {tune,step,samples,clears,memory};
}

test("derive a threshold on an unnamed device, clear both buffers, reuse without new probes",async t=>{
  const m=await mock(t,{isFallbackAdapter:false});
  await m.tune();
  assert.deepEqual(m.clears,[[m.memory.kv,0,4194304],[m.memory.state]]);
  const count=m.samples.length;
  assert.ok(count>0 && count<=140);
  for (const n of [416,417,511,128]) {
    const {stats,grid}=m.step(n);
    assert.equal(stats.attentionMode,"calibrated");
    assert.equal(stats.calibration.threshold,417);
    assert.equal(stats.sharedSteps,Number(n>=417));
    assert.deepEqual(grid,[n>=417?8:16,Math.ceil(n/32)]);
    assert.equal(m.samples.length,count);
  }
});

test("clean up synthetic KV and propagate GPU failure",async t=>{
  const m=await mock(t,{isFallbackAdapter:false},true);
  await assert.rejects(m.tune(),/lost/);
  assert.deepEqual(m.clears,[[m.memory.kv,0,4194304],[m.memory.state]]);
});

test("a software adapter keeps the original pipeline and receives no probes",async t=>{
  const m=await mock(t,{isFallbackAdapter:true});
  await m.tune();
  assert.equal(m.samples.length,0);
  assert.equal(m.step(511).stats.calibration.threshold,null);
  assert.deepEqual(m.step(511).grid,[16,16]);
});
