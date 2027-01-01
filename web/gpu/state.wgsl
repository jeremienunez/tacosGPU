// Device-owned stream. Only the error word and completed IDs are copied back.
struct Planes {
  sign: vec4u, bits: array<vec4u,7>, scale: vec4f, total: vec4u,
}
struct State {
  pos: u32,
  bad: atomic<u32>,
  // The tokens of the context, then the one chosen after the last: it is only compared with
  // the end of the text.
  ids: array<u32,513>,
  hidden: array<f32,2048>,
  x: array<f32,6144>,
  tmp: array<f32,4096>,
  packed: array<Planes,48>,
  lut: array<f32,12288>,
  logits: array<f32,151669>,
  winners: array<u32,297>,
}
@group(0) @binding(0) var<storage,read_write> a: State;
@group(0) @binding(1) var<storage,read> w: array<vec4u>;
@group(0) @binding(2) var<storage,read> gains: array<f32>;
@group(0) @binding(3) var<storage,read> turns: array<vec2f>;
@group(0) @binding(4) var<storage,read_write> kv: array<f32>;

// One vec4 of masks per 128 weights, followed by packed binary16 scales.
fn factor(blocks: u32, b: u32) -> f32 {
  return unpack2x16float(w[blocks + b/8u][b/2u % 4u])[b%2u];
}
@compute @workgroup_size(64)
fn embed(@builtin(global_invocation_id) id: vec3u) {
  let i = id.x;
  let b = a.ids[a.pos]*16u + i/128u;
  let scale = factor(151669u*16u,b);
  let bit = w[b][(i/32u)%4u] & (1u << (i%32u));
  a.hidden[i] = select(-scale,scale,bit!=0u);
}

var<workgroup> sum: array<f32,128>;
fn reduce(i:u32, n:u32, v:f32) -> f32 {
  sum[i]=v;
  for(var d=n/2u;d>0u;d>>=1u){
    workgroupBarrier();
    if(i<d){sum[i]+=sum[i+d];}
  }
  workgroupBarrier();
  return sum[0];
}

fn norm(i:u32,offset:u32) {
  var ss=0.0;
  for(var j=i;j<2048u;j+=128u){
    let h=a.hidden[j];
    ss+=h*h;
  }
  let total=reduce(i,128u,ss);
  if(i==0u && !(total>=0.0 && total<3.4e38)){atomicStore(&a.bad,1u);}
  let inv=inverseSqrt(total*(1.0/2048.0)+1e-6);
  for(var j=i;j<2048u;j+=128u){
    a.x[j]=a.hidden[j]*inv*gains[offset+j];
  }
}
@compute @workgroup_size(128)
fn attNorm(@builtin(local_invocation_index) i:u32){norm(i,0u);}
@compute @workgroup_size(128)
fn ffnNorm(@builtin(local_invocation_index) i:u32){norm(i,2304u);}

// Qwen3 rotates the first and second halves of each normalized head.
@compute @workgroup_size(64)
fn rotate(@builtin(workgroup_id) g:vec3u,@builtin(local_invocation_index) i:u32){
  let j=g.x*128u+i;
  let q=g.x<16u;
  let off=select(2176u,2048u,q);
  let x=a.tmp[j];
  let y=a.tmp[j+64u];
  let inv=inverseSqrt(reduce(i,64u,x*x+y*y)*(1.0/128.0)+1e-6);
  let c=turns[a.pos*64u+i];
  let z=x*inv*gains[off+i];
  let t=y*inv*gains[off+i+64u];
  let l=z*c.x-t*c.y;
  let r=z*c.y+t*c.x;
  if(q){
    a.tmp[j]=l;
    a.tmp[j+64u]=r;
  }else{
    // K packs 32 consecutive positions per stripe for coalesced reads.
    // V keeps each head contiguous in time. This binding covers one block.
    let k=j-2048u;
    let stripe=(a.pos>>5u)*32768u+(a.pos&31u);
    kv[stripe+k*32u]=l;
    kv[stripe+(k+64u)*32u]=r;
    let v=524288u+(k/128u)*65536u+a.pos*128u+i;
    kv[v]=a.tmp[j+1024u];
    kv[v+64u]=a.tmp[j+1088u];
  }
}

var<workgroup> scores:array<f32,512>;
var<workgroup> query:array<f32,128>;
@compute @workgroup_size(128)
fn attention(@builtin(workgroup_id) group:vec3u,@builtin(local_invocation_index) i:u32){
  let h=group.x;
  let base=(h/2u)*128u;
  let n=a.pos+1u;
  query[i]=a.tmp[h*128u+i];
  workgroupBarrier();
  var high=-3.4e38;
  for(var k=i;k<n;k+=128u){
    var s=0.0;
    let stripe=(k>>5u)*32768u+(k&31u);
    for(var j=0u;j<128u;j++){
      s+=query[j]*kv[stripe+(base+j)*32u];
    }
    s*=0.08838834765;
    scores[k]=s;
    high=max(high,s);
  }
  sum[i]=high;
  for(var d=64u;d>0u;d>>=1u){
    workgroupBarrier();
    if(i<d){sum[i]=max(sum[i],sum[i+d]);}
  }
  workgroupBarrier();
  let largest=sum[0];
  workgroupBarrier();
  var s=0.0;
  for(var k=i;k<n;k+=128u){
    let p=exp(scores[k]-largest);
    scores[k]=p;
    s+=p;
  }
  let inv=1.0/reduce(i,128u,s);
  var v=0.0;
  for(var k=0u;k<n;k++){
    v+=scores[k]*kv[524288u+base*512u+k*128u+i];
  }
  a.x[h*128u+i]=v*inv;
}
var<workgroup> indices:array<u32,128>;
fn better(x:u32,y:u32)->u32{
  let l=a.logits[x];
  let r=a.logits[y];
  return select(x,y,r>l || (r==l && y<x));
}
fn winner(i:u32, v:u32)->u32{
  indices[i]=v;
  for(var d=64u;d>0u;d>>=1u){
    workgroupBarrier();
    if(i<d){indices[i]=better(indices[i],indices[i+d]);}
  }
  workgroupBarrier();
  return indices[0];
}
@compute @workgroup_size(128)
fn shortlist(@builtin(local_invocation_index) i:u32,@builtin(workgroup_id) g:vec3u){
  var best=0u;
  for(var j=i;j<512u;j+=128u){
    let k=g.x*512u+j;
    if(k<151669u){
      if(!(abs(a.logits[k])<3.4e38)){atomicStore(&a.bad,1u);}
      best=better(best,k);
    }
  }
  let top=winner(i,best);
  if(i==0u){a.winners[g.x]=top;}
}
@compute @workgroup_size(128)
fn choose(@builtin(local_invocation_index) i:u32){
  var best=a.winners[i];
  for(var j=i+128u;j<297u;j+=128u){best=better(best,a.winners[j]);}
  let top=winner(i,best);
  if(i==0u){a.pos+=1u;a.ids[a.pos]=top;}
}
@compute @workgroup_size(1)
fn advance(){a.pos+=1u;}
