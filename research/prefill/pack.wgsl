// One group reduces one head and packs its four units of 32 values.
// Reuse sum from state.wgsl and the scratch arrays from products.wgsl.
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
  sum[i]=total/den;
  workgroupBarrier();

  // Keep the four-value grouping, rounding and bit order of quantize.
  let unit=i/8u;
  let pos=i%8u;
  let start=unit*8u;
  var v=vec4f(0.0);
  if(i<32u){
    let j=i*4u;
    v=vec4f(sum[j],sum[j+1u],sum[j+2u],sum[j+3u]);
    let m=abs(v);
    maxima[i]=max(max(m.x,m.y),max(m.z,m.w));
  }
  workgroupBarrier();
  if(i<32u){
    var high=0.0;
    for(var k=0u;k<8u;k++){high=max(high,maxima[start+k]);}
    if(!(high<3.4e38)){atomicStore(&a.bad,1u);}
    let mag=vec4u(min(round(abs(v)*(127.0/max(high,1e-30))),vec4f(127.0)));
    let value=mag | select(vec4u(0),vec4u(128),v<vec4f(0.0));
    bytes[i]=value.x|(value.y<<8u)|(value.z<<16u)|(value.w<<24u);
    if(pos==0u){scales[unit]=high/127.0;}
  }
  workgroupBarrier();
  if(i<32u){
    var mask=0u;
    var parts=0u;
    for(var k=0u;k<8u;k++){
      let data=bytes[start+k];
      let bits=(data>>pos)&0x01010101u;
      mask|=((bits*0x01020408u)>>24u)<<(4u*k);
      parts+=(data&0x007f007fu)+((data>>8u)&0x007f007fu);
    }
    planes[i]=mask;
    if(pos==0u){totals[unit]=(parts&65535u)+(parts>>16u);}
  }
  workgroupBarrier();
  if(i<8u){
    let p=vec4u(planes[i],planes[i+8u],planes[i+16u],planes[i+24u]);
    if(i<7u){a.packed[g.x].bits[i]=p;}
    else{
      a.packed[g.x].sign=p;
      a.packed[g.x].scale=vec4f(scales[0],scales[1],scales[2],scales[3]);
      a.packed[g.x].total=vec4u(totals[0],totals[1],totals[2],totals[3]);
    }
  }
}
