import {sumTree} from "./kernel.mjs";

// One work item owns a channel and its causal four-tap delay line.
export function causal(kernel,channels){
  return kernel("causal","x taps +history +y",128,`
    let i=id.x;
    let past=i*3u;
    var sum=x[i]*taps[i*4u+3u];
    for(var j=0u;j<3u;j++){sum+=history[past+j]*taps[i*4u+j];}
    history[past]=history[past+1u];
    history[past+1u]=history[past+2u];
    history[past+2u]=x[i];
    y[i]=sum/(1.0+exp(-sum));
  `);
}

export function gates(kernel,width){
  return kernel("decay","x:vec4f alpha:vec4f beta:vec4f factor bias +out:vec2f",64,`
    var u=vec2f(0.0);
    for(var j=t;j<${width/4}u;j+=64u){
      let i=g.x*${width/4}u+j;
      u+=vec2f(dot(x[j],alpha[i]),dot(x[j],beta[i]));
    }
    s[t]=u;
    ${sumTree(64)}
    if(t==0u){
      let v=s[0].x+bias[g.x];
      let decay=exp(factor[g.x]*(max(v,0.0)+log(1.0+exp(-abs(v)))));
      out[g.x]=vec2f(decay,1.0/(1.0+exp(-s[0].y)));
    }
  `,"var<workgroup> s:array<vec2f,64>;");
}

// One workgroup owns a value head. The recurrent matrix is laid out
// as [head,key,value]. Each lane updates one entire column in place.
export function recurrent(kernel){
  return kernel("delta","mixed rates:vec2f +matrix +out",128,`
    let base=(g.x%16u)*128u+t;
    let q=mixed[base];
    let k=mixed[2048u+base];
    s[t]=vec2f(q*q,k*k);
    workgroupBarrier();
    ${sumTree(128)}
    let factors=inverseSqrt(s[0]+vec2f(1e-6));
    kg[t]=vec2f(q*0.08838834765,k)*factors;
    workgroupBarrier();
    let rate=rates[g.x];
    let column=g.x*16384u+t;
    var predicted=0.0;
    for(var i=0u;i<128u;i++){
      predicted+=kg[i].y*matrix[column+128u*i];
    }
    let h=g.x*128u+t;
    let diff=(mixed[4096u+h]-rate.x*predicted)*rate.y;
    var accum=0.0;
    for(var i=0u;i<128u;i++){
      let address=column+128u*i;
      let v=rate.x*matrix[address]+diff*kg[i].y;
      matrix[address]=v;
      accum+=kg[i].x*v;
    }
    out[h]=accum;
  `,"var<workgroup> s:array<vec2f,128>;var<workgroup> kg:array<vec2f,128>;");
}

export function applyGate(kernel,heads){
  return kernel("gated rms","x z gamma +out",128,`
    let i=id.x;
    s[t]=x[i]*x[i];
    ${sumTree(128)}
    let inv=inverseSqrt(s[0]/128.0+1e-6);
    let dst=(g.x%16u)*${heads/16}u+g.x/16u;
    out[dst*128u+t]=x[i]*inv*gamma[t]*z[i]/(1.0+exp(-z[i]));
  `,"var<workgroup> s:array<f32,128>;");
}
