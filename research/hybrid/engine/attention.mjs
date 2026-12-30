import {sumTree} from "./kernel.mjs";

export function rope(kernel,key){
  return kernel(key?"append keys":"queries",
    key?"state:u32 x gamma v +cache":"state:u32 x gamma +cache",256,`
      let i=${key?256:512}u*g.x+t;
      s[t]=x[i]*x[i];
      ${sumTree(256)}
      let inv=inverseSqrt(s[0]/256.0+1e-6);
      let pos=state[0];
      var val=x[i]*inv*gamma[t];
      if(t<64u){
        let j=t^32u;
        let paired=x[i-t+j]*inv*gamma[j];
        let angle=f32(pos)*pow(1e7,-f32(t%32u)/32.0);
        val=val*cos(angle)+select(-paired,paired,t>=32u)*sin(angle);
      }
      ${key?`let at=pos*2048u+id.x;
      cache[at]=val; cache[at+1024u]=v[id.x];`:"cache[id.x]=val;"}
    `,"var<workgroup> s:array<f32,256>;");
}

export function attention(kernel,heads) {
  return kernel("attention","state:u32 q:vec4f gate cache:vec4f +y",128,`
    let head=g.x;
    let group=head/${heads/4}u;
    let count=state[0]+1u;
    var mx=-3.4e38;
    for(var j=t;j<count;j+=128u){
      var score=0.0;
      for(var d=0u;d<64u;d++){
        score+=dot(q[head*64u+d],cache[j*512u+group*64u+d]);
      }
      score/=16.0;
      weights[j]=score;
      mx=max(mx,score);
    }
    s[t]=mx;
    ${sumTree(128,"max(s[t],s[t+i])")}
    let high=s[0];
    workgroupBarrier();
    var sum=0.0;
    for(var j=t;j<count;j+=128u){
      let e=exp(weights[j]-high);
      weights[j]=e;
      sum+=e;
    }
    s[t]=sum;
    ${sumTree(128)}
    var value=vec2f(0.0);
    for(var j=0u;j<count;j++){
      let row=cache[j*512u+256u+group*64u+t/2u];
      value+=select(row.xy,row.zw,t%2u==1u)*weights[j];
    }
    for(var i=0u;i<2u;i++){
      let d=2u*t+i;
      let z=gate[512u*head+256u+d];
      y[256u*head+d]=value[i]/s[0]/(1.0+exp(-z));
    }
  `,"var<workgroup> s:array<f32,128>;var<workgroup> weights:array<f32,512>;");
}
