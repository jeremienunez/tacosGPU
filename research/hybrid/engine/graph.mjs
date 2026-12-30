import {program,sumTree} from "./kernel.mjs";
import {normalize,rotate,product,lookup,quant} from "./projection.mjs";
import {gates,causal,recurrent,applyGate} from "./linear.mjs";
import {rope,attention} from "./attention.mjs";

// Build the per-token schedule once. Only the cursor and input IDs
// change between submissions. KV, convolution and matrix states are distinct.
export function graph(device,alloc,c,{weights,masks}){
  const {width:w,ff,heads,queries,block}=c;
  const kernel=program(device);
  const arrays=n=>alloc(n*4);
  const values=heads*128, mixedWidth=4096+values;
  const x=arrays(w), plain=arrays(w), rot=arrays(ff), packed=arrays(ff/128*36);
  const tmp=arrays(Math.max(mixedWidth,queries*512)), gate=arrays(ff), up=arrays(ff);
  const mixed=arrays(mixedWidth), gatesBuf=arrays(2*heads), core=arrays(values), normed=arrays(values);
  const q=arrays(queries*256),k=arrays(1024),v=arrays(1024);
  const state=arrays(516),scores=arrays(248320),bests=arrays(2*970);
  const memory=[],body=[],predict=[];
  const persistent=n=>{const b=arrays(n);memory.push(b);return b;};
  const get=(name)=>weights[name]||(()=>{throw Error("Missing "+name);})();
  const rotateInput=(dst,src,size)=>{
    dst.push(rotate(kernel,block,false)(size/block,[src,masks[size],rot]));
    dst.push(quant(kernel)(size/512,[rot,packed]));
  };
  const mm=(dst,t,out,add=false)=>{
    if(!t.bits||t.rows%8||t.cols%128||t.rows*4>out.size)throw Error("Invalid matrix");
    dst.push(product(kernel,t.cols,add)(t.rows/8,[packed,t.bits,t.scale,out]));
  };
  const embed=get('token_embd.weight');
  body.push(lookup(kernel,w)(w/128,[state,embed.bits,embed.scale,plain]));
  body.push(rotate(kernel,block,true)(w/block,[plain,masks[w],x]));
  for(let n=0;n<c.layers;n++){
    const wt=(name)=>get("blk."+n+"."+name+".weight");
    const dense=name=>wt(name).data;
    const project=(name,out,add=false)=>mm(body,wt(name),out,add);
    const norm=name=>{
      body.push(normalize(kernel,w)(1,[x,dense(name),plain]));
      rotateInput(body,plain,w);
    };
    norm("attn_norm");
    if(n%4!==3){
      project("attn_qkv",tmp);
      project("attn_gate",gate);
      body.push(gates(kernel,w)(heads,[plain,dense("ssm_alpha"),dense("ssm_beta"),
        get("blk."+n+".ssm_a").data,get("blk."+n+".ssm_dt.bias").data,gatesBuf]));
      body.push(causal(kernel,mixedWidth)(mixedWidth/128,[tmp,dense("ssm_conv1d"),persistent(3*mixedWidth),mixed]));
      body.push(recurrent(kernel)(heads,[mixed,gatesBuf,persistent(heads*128*128),core]));
      body.push(applyGate(kernel,heads)(heads,[core,gate,dense("ssm_norm"),normed]));
      rotateInput(body,normed,values);
      project("ssm_out",x,true);
    }else{
      const cache=persistent(512*2048);
      project("attn_q",tmp);project("attn_k",k);project("attn_v",v);
      body.push(rope(kernel,false)(queries,[state,tmp,dense('attn_q_norm'),q]));
      body.push(rope(kernel,true)(4,[state,k,dense('attn_k_norm'),v,cache]));
      body.push(attention(kernel,queries)(queries,[state,q,tmp,cache,normed]));
      rotateInput(body,normed,queries*256);
      project("attn_output",x,true);
    }
    norm("post_attention_norm");
    project("ffn_gate",gate);project("ffn_up",up);
    body.push(kernel("swiglu","+x y",128,
      "let v=x[id.x];x[id.x]=(v/(1.0+exp(-v)))*y[id.x];")(ff/128,[gate,up]));
    rotateInput(body,gate,ff);project("ffn_down",x,true);
  }
  predict.push(normalize(kernel,w)(1,[x,get('output_norm.weight').data,plain]));
  rotateInput(predict,plain,w);
  mm(predict,weights['output.weight']??embed,scores);
  const pair=`var<workgroup> best:array<vec2u,256>;
    fn better(a:vec2u,b:vec2u)->vec2u{
      let x=bitcast<f32>(a.x);let y=bitcast<f32>(b.x);
      return select(a,b,y>x||(y==x&&b.y<a.y));
    }`;
  const reduce=`workgroupBarrier();
    for(var stride=128u;stride>0u;stride>>=1u){
      if(t<stride){best[t]=better(best[t],best[t+stride]);}
      workgroupBarrier();
    }`;
  predict.push(kernel("shortlist","logits +dst:vec2u",256,`
      best[t]=vec2u(bitcast<u32>(logits[id.x]),id.x);
      ${reduce}
      if(t==0u){dst[g.x]=best[0];}
    `,pair)(970,[scores,bests]));
  predict.push(kernel("winner","src:vec2u +state:u32",256,`
      var a=src[t];for(var j=t+256u;j<970u;j+=256u){a=better(a,src[j]);}
      best[t]=a;
      ${reduce}
      if(t==0u){
        let tok=best[0].y;
        state[0]+=1u;
        state[4u+state[0]]=tok;
      }
    `,pair)(1,[bests,state]));
  const next=kernel("position","+state:u32",1,"state[0]+=1u;")(1,[state]);
  return {state,body,predict,next,memory,scores};
}
