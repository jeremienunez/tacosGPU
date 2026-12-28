// One group per KV head and stripe. The x and y components follow the
// even and odd query heads, each with its own 130-float stripe in logits.
var<workgroup> dots: array<vec2f,128>;
var<workgroup> local: array<vec2f,32>;

@compute @workgroup_size(128)
fn attention(@builtin(workgroup_id) g:vec3u, @builtin(local_invocation_index) i:u32) {
  let key=i%32u;
  let lane=i/32u;
  let n=min(32u,a.pos+1u-g.y*32u);
  let out0=(g.x*2u*16u+g.y)*130u;
  let out1=out0+16u*130u;
  if(key<n){
    let off=g.y*32768u+g.x*4096u+key;
    let q=g.x*256u+lane*32u;
    var even=vec4f(0.0);
    var odd=vec4f(0.0);
    for(var j=0u;j<32u;j+=4u){
      let b=off+(lane*32u+j)*32u;
      let k=vec4f(kv[b],kv[b+32u],kv[b+64u],kv[b+96u]);
      let u=q+j;
      let v=u+128u;
      even+=vec4f(a.tmp[u],a.tmp[u+1u],a.tmp[u+2u],a.tmp[u+3u])*k;
      odd+=vec4f(a.tmp[v],a.tmp[v+1u],a.tmp[v+2u],a.tmp[v+3u])*k;
    }
    dots[i]=vec2f((even.x+even.y)+(even.z+even.w),(odd.x+odd.y)+(odd.z+odd.w));
  }
  workgroupBarrier();
  if(i<n){
    let s=(dots[i]+dots[i+32u])+(dots[i+64u]+dots[i+96u]);
    local[i]=s*0.08838834765;
  }
  workgroupBarrier();
  // All partial dots have been consumed. Reuse their first 32 slots
  // for weights while local remains read-only during the maximum scan.
  if(i<n){
    var high=vec2f(-3.4e38);
    for(var j=0u;j<n;j++){high=max(high,local[j]);}
    dots[i]=exp(local[i]-high);
    if(i==0u){
      a.logits[out0+128u]=high.x;
      a.logits[out1+128u]=high.y;
    }
  }
  workgroupBarrier();
  if(i==0u){
    var den=vec2f(0.0);
    for(var j=0u;j<n;j++){den+=dots[j];}
    a.logits[out0+129u]=den.x;
    a.logits[out1+129u]=den.y;
  }

  // Keep the four independent V sums and the same tail order as stripes.
  let v=524288u+g.x*65536u+g.y*4096u+i;
  var t0=vec2f(0.0);
  var t1=vec2f(0.0);
  var t2=vec2f(0.0);
  var t3=vec2f(0.0);
  var j=0u;
  for(;j+4u<=n;j+=4u){
    let b=v+j*128u;
    t0+=dots[j]*kv[b];
    t1+=dots[j+1u]*kv[b+128u];
    t2+=dots[j+2u]*kv[b+256u];
    t3+=dots[j+3u]*kv[b+384u];
  }
  for(;j<n;j++){t0+=dots[j]*kv[v+j*128u];}
  let totalsKV=(t0+t1)+(t2+t3);
  a.logits[out0+i]=totalsKV.x;
  a.logits[out1+i]=totalsKV.y;
}
