import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

const rtx = { vendor:"nvidia", architecture:"blackwell", isFallbackAdapter:false };
function build(t, flags={}) {
  const dir = mkdtempSync(join(tmpdir(),"rtx-"));
  t.after(()=>rmSync(dir,{recursive:true,force:true}));
  const env = {...process.env,SPAN:"16",SPLIT:"1",PREFILL_PROFILE:"auto",
    SHARE_KV:"architecture",FUSE_PACK:"0",ATTENTION_SYNC:"original",RTX_REDUCTION:"fma",...flags};
  execFileSync(process.execPath,["research/prefill/build.mjs",dir],{env,stdio:"pipe"});
  return join(dir,"gpu","graph.mjs");
}

async function compile(t,info,flags,integer=true) {
  globalThis.GPUShaderStage={COMPUTE:4};
  t.after(()=>{delete globalThis.GPUShaderStage;});
  const {graph}=await import(pathToFileURL(build(t,flags)));
  const modules=[], products=[];
  const device={
    adapterInfo:info,
    createBindGroupLayout(){}, createPipelineLayout(){},
    pushErrorScope(){}, async popErrorScope(){return null;},
    createShaderModule({code}) { modules.push(code);return {code}; },
    async createComputePipelineAsync({compute}) {
      if(compute.entryPoint==="product")products.push(compute.constants);
      return compute;
    },
  };
  const ops=await graph(device,"standard",integer);
  return {modules,products,ops};
}

test("ordered projection changes only the Blackwell decode shader",async t=>{
  const legacy=await compile(t,rtx,{RTX_REDUCTION:"original"});
  const ordered=await compile(t,rtx);
  assert.notEqual(ordered.modules[0],legacy.modules[0],"expected a specialized projection");
  assert.deepEqual(ordered.modules.slice(1),legacy.modules.slice(1));
  assert.deepEqual(ordered.products,legacy.products);
});

test("reject other flags, keep F32 and all unmatched devices on the old paths", async t=>{
  for (const flags of [
    {RTX_REDUCTION:"on"}, {RTX_REDUCTION:"ordered"}, {PREFILL_PROFILE:"four"},
    ...["0","1","auto","calibrate"].map(SHARE_KV=>({SHARE_KV})),
  ]) assert.throws(()=>build(t,flags),/Invalid RTX reduction/);
  const old = {RTX_REDUCTION:"original"};
  const f32 = await compile(t,rtx,{},false);
  assert.deepEqual(f32.modules,["standard"]);
  assert.equal(record(f32.ops).stats.projectionReduction,undefined);
  for (const info of [
    undefined, {}, {...rtx,isFallbackAdapter:undefined}, {...rtx,isFallbackAdapter:true},
    {...rtx,architecture:"ada"}, {...rtx,vendor:"intel"},
    {...rtx,vendor:"intel",architecture:"xe-lpg"},
    {...rtx,vendor:"qualcomm",architecture:"adreno-8xx"},
  ]) {
    const current=await compile(t,info);
    const original=await compile(t,info,old);
    assert.deepEqual(current.modules,original.modules);
    assert.deepEqual(current.products,original.products);
    assert.equal(record(current.ops).stats.projectionReduction,"original");
    assert.equal(record(original.ops).stats.projectionReduction,undefined);
  }
});

function record(ops, count=1) {
  const calls=[];
  const stats={blocks:0,heads:0,dispatches:0};
  let op;
  const pass={
    setPipeline(input){op=input;},setBindGroup(){},
    dispatchWorkgroups(x,y,z){calls.push([op.entryPoint,op.constants,x,y,z]);},
  };
  ops.record(pass,{layers:Array.from({length:28},()=>[])},count===1,stats,129,count);
  return {calls,stats};
}

test("all grids, including the padded vocabulary edge, keep 16 decode lanes",async t=>{
  const {ops,modules:[source]}=await compile(t,rtx);
  const {ops:original}=await compile(t,rtx,{RTX_REDUCTION:"original"});
  assert.deepEqual(record(ops,16),record(original,16));
  const {calls,stats}=record(ops);
  assert.deepEqual(calls,record(original).calls);
  assert.equal(stats.projectionReduction,"fma");
  assert.equal(stats.sharedSteps,0);
  assert.equal(stats.dispatches,370);
  const products=calls.filter(([entry])=>entry==="product");
  assert.equal(products.length,28*4+1);
  const shapes=[[4096,16,0],[2048,16,1],[12288,16,3],[2048,48,1]];
  assert.deepEqual(products.map(([,s])=>[s.ROWS,s.WIDTH,s.MODE]),
    [...Array.from({length:28},()=>shapes).flat(),[151669,16,2]]);
  for (const [,spec,x,y,z] of products) {
    assert.equal(spec.LANES,16);
    assert.equal(z,1);
    assert.equal(x*y*8,spec.MODE===2 ? 153600 : spec.ROWS);
  }
  for(const [which,axis] of [["row","x"],["other","y"]]) {
    const guard = "if("+which+"<ROWS){";
    const start=source.indexOf(guard,source.indexOf("fn storeTerms("));
    assert.ok(start>=0);
    const guarded=source.slice(start,source.indexOf("}",start));
    assert.ok(guarded.includes("let at="+which+"*WIDTH+b;"));
    assert.ok(guarded.includes("scale."+axis+"=factor(ROWS*WIDTH,at);"));
    assert.ok(guarded.includes("v."+axis+"=binaryDot(w[at],b);"));
  }
  assert.ok(source.includes("if(other<ROWS){put(other,p.y);}"));
  assert.ok(source.includes("let other=select(row+1u,row+ROWS/2u,MODE==3u);"));
});

const add = (a,b)=>Math.fround(a+b);
const sum = terms=>terms.reduce(add,0);

function reference(terms) {
  return sum(Array.from({length:4},(_,j)=>sum(terms.filter((_,b)=>b%4===j))));
}

function legacy(terms) {
  const lanes=Array.from({length:16},(_,j)=>sum(terms.filter((_,b)=>b%16===j)));
  return sum(lanes.slice(0,4).map((v,j)=>add(v,sum([lanes[j+4],lanes[j+8],lanes[j+12]]))));
}

// Extract each read offset from the generated shader. Model f32 roundoff
// after every addition. This tests reduction order, not device compilation.
test("16 lanes reproduce four strided sums on cancellation and all 48-block tiles",async t=>{
  const {modules:[source]}=await compile(t,rtx);
  const product=source.slice(source.indexOf("fn product("));
  assert.equal(product.match(/workgroupBarrier\(\);/g).length,2);
  assert.ok(product.includes("let pair=(g.x+256u*g.y)*4u+i/16u;"));
  assert.ok(product.includes("let lane=i%16u;"));
  assert.ok(product.includes("storeTerms(i,row,other,lane);"));
  assert.ok(product.includes("storeTerms(i+64u,row,other,lane+16u);"));
  assert.ok(product.includes("storeTerms(i+128u,row,other,lane+32u);"));
  assert.equal(product.match(/if\(WIDTH==48u\)/g).length,2);
  assert.ok(product.includes("if(lane<4u){"));
  const at=[...product.matchAll(/accumulate\(i(?:\+(\d+)u)?,/g)].map(m=>Number(m[1]??0));
  assert.deepEqual(at,[0,4,8,12,64,68,72,76,128,132,136,140]);
  assert.ok(product.includes("let p=partial[i].xy+partial[i+1u].xy+partial[i+2u].xy+partial[i+3u].xy;"));
  let seed=812;
  for (const width of [16,48]) {
    const cancellation=new Array(width).fill(0);
    cancellation[0]=2**26;
    cancellation[4]=-(2**26);
    cancellation[width===16 ? 8 : 16]=1;
    assert.equal(legacy(cancellation),0);
    assert.equal(reference(cancellation),1);
    for(let n=0;n<64;n++){
      const rows=Array.from({length:4},()=>Array.from({length:width},()=>{
        seed=(Math.imul(seed,1664525)+1013904223)>>>0;
        return Math.fround((seed/2**32-0.5)*2**(seed%30));
      }));
      if(!n)rows[0]=cancellation;
      const partial=Array(width*4);
      for(let i=0;i<64;i++){
        for(let tile=0;tile<width/16;tile++){
          partial[i+tile*64]=rows[i>>4][i%16+tile*16];
        }
      }
      for(let base=0;base<64;base+=16){
        const groups=Array.from({length:4},(_,j)=>sum(at.slice(0,width/4).map(o=>partial[base+j+o])));
        assert.equal(sum(groups),reference(rows[base/16]));
      }
    }
  }
});

test("interleave scale and dot pairs and delay scaling until the ordered FMA",async t=>{
  const {modules:[source]}=await compile(t,rtx);
  assert.ok(source.includes("partial:array<vec4f,192>"));
  assert.ok(source.includes("partial[index]=vec4f(scale,v);"));
  assert.ok(source.includes("let t=partial[index];return fma(t.xy,t.zw,v);"));
  assert.ok(source.includes("partial[i]=vec4f(p,0.0,0.0);"));
  assert.ok(!source.includes("var<workgroup> coeff:"));
  // A positive binary16 factor and an f32 dot. Rounding just the
  // product first can lose the bit that survives cancellation.
  const scale=1+2**-10, dot=1-2**-20, prior=Math.fround(-scale*dot);
  assert.notEqual(Math.fround(prior+scale*dot),Math.fround(prior+Math.fround(scale*dot)));
});
