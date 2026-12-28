// One group per query head and 32-key stripe. During attention the
// vocabulary scratch is idle. Store a local softmax numerator plus
// its maximum and denominator. 16 * 16 * 130 floats fit at context 512.
var<workgroup> dots: array<f32,128>;
var<workgroup> local: array<f32,32>;

@compute @workgroup_size(128)
fn attention(@builtin(workgroup_id) g:vec3u, @builtin(local_invocation_index) i:u32) {
  let h=g.x;
  let key=i%32u;
  let lane=i/32u;
  let n=min(32u,a.pos+1u-g.y*32u);
  let base=(h/2u)*65536u;
  let off=g.y*32768u+(h/2u)*4096u+min(key,n-1u);
  let out=(h*16u+g.y)*130u;
  let q=h*128u+lane*32u;
  var acc=vec4f(0.0);
  for(var j=0u;j<32u;j+=4u){
    let b=off+(lane*32u+j)*32u;
    let u=q+j;
    let t=vec4f(a.tmp[u],a.tmp[u+1u],a.tmp[u+2u],a.tmp[u+3u]);
    acc+=t*vec4f(kv[b],kv[b+32u],kv[b+64u],kv[b+96u]);
  }
  dots[i]=(acc.x+acc.y)+(acc.z+acc.w);
  workgroupBarrier();
  if(i<32u){
    let v=(dots[i]+dots[i+32u])+(dots[i+64u]+dots[i+96u]);
    local[i]=select(-3.4e38,v*0.08838834765,i<n);
  }
  workgroupBarrier();
  var high=-3.4e38;
  for(var j=0u;j<32u;j++){high=max(high,local[j]);}
  workgroupBarrier();
  if(i<32u){local[i]=exp(local[i]-high);}
  workgroupBarrier();
  if(i==0u){
    var den=0.0;
    for(var j=0u;j<32u;j++){den+=local[j];}
    a.logits[out+128u]=high;
    a.logits[out+129u]=den;
  }
  let v=524288u+base+g.y*4096u+i;
  var t=vec4f(0.0);
  var j=0u;
  for(;j+4u<=n;j+=4u){
    let b=v+j*128u;
    t+=vec4f(local[j],local[j+1u],local[j+2u],local[j+3u])*
       vec4f(kv[b],kv[b+128u],kv[b+256u],kv[b+384u]);
  }
  for(;j<n;j++){t.x+=local[j]*kv[v+j*128u];}
  a.logits[out+i]=(t.x+t.y)+(t.z+t.w);
}

@compute @workgroup_size(128)
fn combine(@builtin(workgroup_id) g:vec3u,@builtin(local_invocation_index) i:u32) {
  let base=g.x*16u*130u;
  let tiles=a.pos/32u+1u;
  var highest=-3.4e38;
  for(var t=0u;t<tiles;t++){
    highest=max(highest,a.logits[base+t*130u+128u]);
  }
  var total=0.0;
  var den=0.0;
  for(var t=0u;t<tiles;t++){
    let b=base+t*130u;
    let wgt=exp(a.logits[b+128u]-highest);
    total+=wgt*a.logits[b+i];
    den+=wgt*a.logits[b+129u];
  }
  a.x[g.x*128u+i]=total/den;
}
