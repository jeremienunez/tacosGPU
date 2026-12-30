import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync as read} from "node:fs";
import {makeLoader} from "./loader.mjs";
import {plan,admit,profiles,defaultContext} from "./admission.mjs";
import {score,results} from "./score.mjs";
import {bridge} from "./adapter.mjs";
import {evaluate,confirm} from "./runner.mjs";
import {drive} from "./bench/page.mjs";
import {decoder} from "./decode.mjs";

const wasm=read(process.env.PTQ_WASM);
const buffer=(...v)=>Buffer.from(v);
function manifest(size){
  const p=profiles[size];
  const tensors={};
  for(let i=0;i<({4:201,9:202,27:402}[size]);i++){
    tensors[i]={kind:"ternary",block:128,container:"ptq1_0",K:128,N:1,weight:{src:"data",off:32*(i+1),len:28}};
  }
  return {version:2,tensors,arch:{model_type:"qwen3_5",layers:p.layers,hidden:p.hidden,eos:248046,vocab:248320,
    head_dim:256,kv_heads:4,hybrid:{linear_value_heads:p.heads,linear_head_dim:128,linear_key_heads:16,conv_kernel:4,
    layer_types:Array.from({length:p.layers},(_,i)=>i%4===3?"full":"linear")}}};
}
test("every possible cut in a block and reused tiles preserve previous outputs",async()=>{
  const {split,stats}=await makeLoader(wasm);
  const a=Buffer.alloc(28);
  a[26]=19; a[27]=57;
  // All-zero bytes give negative signs. The byte 255 yields five positive trits.
  const b=Buffer.alloc(28,255);
  b[26]=39;b[27]=61;
  const src=Buffer.concat([a,b]);
  for(let i=0;i<56;i++){
    const bits=[],scales=[];
    const send=split(x=>bits.push(x),x=>scales.push(x),56);
    send(src.subarray(0,i));send(src.subarray(i));send.finish();
    assert.deepEqual(Buffer.concat(scales),buffer(19,57,39,61));
    assert.deepEqual(Buffer.concat(bits),Buffer.concat([Buffer.alloc(16),Buffer.alloc(32,255),Buffer.alloc(16)]));
    assert.throws(send.finish);assert.throws(()=>send(a));
  }
  assert.equal(stats.blocks,112);
  assert.equal(stats.scratchBytes,8192*62);
});
test("reject nonfinite scales, short streams, invalid shape and overflow",async()=>{
  const {split}=await makeLoader(wasm);
  const empty=()=>{};
  for(const size of [0,27,-28,Infinity,NaN])assert.throws(()=>split(empty,empty,size));
  const short=split(empty,empty,28);short(new Uint8Array(27));assert.throws(short.finish);
  const full=split(empty,empty,28);
  assert.throws(()=>full(new Uint8Array(29)));
  const bad=new Uint8Array(28);bad[27]=127;
  assert.throws(()=>full(bad));assert.throws(full.finish);
  assert.throws(()=>bridge(buffer(0,0)));
});
test("full-size chunks and every byte individually have the same digest",async()=>{
  const {split}=await makeLoader(wasm);
  const data=Buffer.alloc(28*8193);
  data.forEach((v,i)=>{data[i]=i%28===27?41:i*197%256});
  function run(span){
    const planes=[],scales=[];
    const f=split(p=>planes.push(p),s=>scales.push(s),data.length);
    for(let i=0;i<data.length;i+=span)f(data.subarray(i,i+span));
    f.finish();return Buffer.concat([...planes,...scales]);
  }
  assert.deepEqual(run(1),run(data.length));
});
test("admission checks hardware binding and a shared budget without 32-bit wrapping",()=>{
  for(const size of ['4','9','27']){
    const p=plan(size,manifest(size),profiles[size].file);
    assert.equal(p.kvBytes,size==='27'?67108864:33554432);
    if(size==='27')assert.ok(p.fixedBytes>2**32);
    const l={maxBufferSize:p.largest,maxStorageBufferBindingSize:p.largest};
    assert.equal(admit(p,l,p.fixedBytes+123,123),"admit");
    assert.equal(admit(p,l,p.fixedBytes+122,123),"memory-budget");
    assert.equal(admit(p,l,NaN,123),"missing-budget");
    l.maxBufferSize--;
    assert.equal(admit(p,l,p.fixedBytes+123,123),"binding-limit");
  }
});
test("reject profile changes, short tensors, missing weights and overlapping ranges",()=>{
  for (const change of [
    m=>m.arch.layers--,m=>m.arch.hybrid.linear_key_heads++,m=>delete m.tensors[3],
    m=>m.tensors[5].weight.len++,m=>m.tensors[7].weight.off=33,m=>m.tensors[10].block=32,
    m=>m.tensors[8].weight.off=2**34,m=>m.tensors[0].K=0,
  ]) {
    const m=manifest("4");change(m);assert.throws(()=>plan("4",m,profiles[4].file));
  }
  assert.throws(()=>plan("4",manifest("4"),profiles[4].file,513));
});
test("strict scoring keeps truncations, malformed answers and mistakes in denominators",()=>{
  assert.equal(score("calcul","15"," 15\n","eos"),"correct");
  assert.equal(score("calcul","15","015","eos"),"format");
  assert.equal(score("ARC","A","A.","eos"),"format");
  assert.equal(score("ARC","A","b","eos"),"wrong");
  assert.equal(score("ARC","A","A","limit"),"truncated");
  assert.equal(score("dialogue",null,"...","limit"),null);
  const rows=["wrong","correct","format","truncated"].map((grade,id)=>({id:String(id),family:"ARC",grade}));
  assert.equal(results(rows).ARC.total,4);
  assert.throws(()=>results([...rows,rows[0]]));
});
test("refuse cache reuse and invalid context before timing",async()=>{
  const req={input:[1,2],limit:5};
  await assert.rejects(evaluate({}, {...req,input:Array(508).fill(1)}),/workload/);
  const engine={generate:async()=>({tokens:[],reusedTokens:1})};
  await assert.rejects(evaluate(engine,req),/Inconsistent/);
  await assert.rejects(decoder(new Blob(["short"]),"4"));
});

test("long answer budgets stay within the 512-token window",async()=>{
  let calls=0;
  const engine={generate:async(ids,options)=>{
    calls++;
    assert.equal(options.maxTokens,384);
    return {tokens:[],reusedTokens:0};
  }};
  await evaluate(engine,{input:Array(128).fill(1),limit:384});
  await assert.rejects(evaluate(engine,{input:Array(129).fill(1),limit:384}));
  await assert.rejects(evaluate(engine,{input:[1],limit:385}));
  assert.equal(calls,1);
});

test("operations use the final marker, reject extra markers and unfinished results",()=>{
  assert.equal(score("operations","17","Total\nRESULTAT=17","eos"),"correct");
  assert.equal(score("operations","17","RESULTAT=17\nRESULTAT=17","eos"),"format");
  assert.equal(score("operations","17","RESULTAT=17\nnot done","eos"),"format");
  assert.equal(score("operations","17","RESULTAT=17","limit"),"truncated");
  assert.equal(score("operations","17","RESULTAT=18","eos"),"wrong");
});

test("bdd_e26_lab_context: the context ceiling of the lab loader is a setting",async()=>{
  for(const size of ['4','9','27']){
    const file=profiles[size].file, base=plan(size,manifest(size),file);
    assert.equal(base.context,defaultContext);
    assert.throws(()=>plan(size,manifest(size),file,defaultContext+1));
    for(const context of [defaultContext*2,defaultContext*4,defaultContext*8]){
      const wide=plan(size,manifest(size),file,context,context);
      assert.equal(wide.kvBytes,base.kvBytes/defaultContext*context);
      assert.equal(wide.recurrentBytes,base.recurrentBytes);
      assert.equal(wide.fixedBytes-wide.kvBytes,base.fixedBytes-base.kvBytes);
      assert.deepEqual(plan(size,manifest(size),file,defaultContext,context),base);
      assert.throws(()=>plan(size,manifest(size),file,context+1,context));
      const told={activation:"int8",kvCache:"f32",maxSeqLen:context};
      confirm(told,wide,file,file);
      assert.throws(()=>confirm({...told,maxSeqLen:defaultContext},wide,file,file),/not the requested/);
      assert.throws(()=>confirm(told,wide,file-1,file),/truncated/);
    }
  }
  const engine={generate:async()=>({tokens:[],reusedTokens:0})};
  const long={input:Array(defaultContext).fill(1),limit:2};
  await assert.rejects(evaluate(engine,long),/workload/);
  await evaluate(engine,{...long,context:defaultContext*2});
});

test("the bench page runs one pass per order and reports the time of each token",async()=>{
  const orders=[{do:"prepare",job:{output:3}},{do:"pass",pass:0},{do:"pass",pass:1},{do:"close"}];
  const sent=[];
  let clock=0, closed=false;
  const adapter={
    prepare:async job=>({version:"stand-in",context:job.output}),
    generate:async(job,onToken)=>{
      if(sent.length===2) throw Error("engine broke");
      for(let i=0;i<job.output;i++){clock+=2;onToken();}
      return {inputTokens:1,answer:"abc"};
    },
    close:async()=>{closed=true;}
  };
  await drive(adapter,{next:async()=>orders.shift(),send:async body=>sent.push(body)},()=>clock);
  assert.deepEqual(sent.map(s=>s.event),["ready","result","failed","closed"]);
  assert.deepEqual(sent[1].token_ms,[2,4,6]);
  assert.equal(sent[1].output_tokens,3);
  assert.equal(sent[1].answer_length,3);
  assert.match(sent[1].answer_sha256,/^ba7816bf/);
  assert.equal(sent[2].reason,"engine broke");
  assert.ok(closed);
});
