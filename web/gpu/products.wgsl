// One group quantizes 256 activations. Each unit contains 32 signed
// magnitudes and one scale. Transpose the eight fields into bit masks.
var<workgroup> maxima:array<f32,64>;
var<workgroup> bytes:array<u32,64>;
var<workgroup> planes:array<u32,64>;
var<workgroup> totals:array<u32,8>;
var<workgroup> scales:array<f32,8>;
@compute @workgroup_size(64)
fn quantize(@builtin(local_invocation_index) i:u32,@builtin(workgroup_id) g:vec3u){
  let j=(g.x*64u+i)*4u;
  let unit=i/8u;
  let pos=i%8u;
  let start=unit*8u;
  let v=vec4f(a.x[j],a.x[j+1u],a.x[j+2u],a.x[j+3u]);
  let m=abs(v);
  maxima[i]=max(max(m.x,m.y),max(m.z,m.w));
  workgroupBarrier();
  var high=0.0;
  for(var k=0u;k<8u;k++){high=max(high,maxima[start+k]);}
  if(!(high<3.4e38)){atomicStore(&a.bad,1u);}
  let mag=vec4u(min(round(m*(127.0/max(high,1e-30))),vec4f(127.0)));
  let value=mag | select(vec4u(0),vec4u(128),v<vec4f(0.0));
  bytes[i]=value.x|(value.y<<8u)|(value.z<<16u)|(value.w<<24u);
  workgroupBarrier();
  var mask=0u;
  var total=0u;
  for(var k=0u;k<8u;k++){
    let data=bytes[start+k];
    let bits=(data>>pos)&0x01010101u;
    mask|=((bits*0x01020408u)>>24u)<<(4u*k);
    total+=(data&0x007f007fu)+((data>>8u)&0x007f007fu);
  }
  planes[i]=mask;
  if(pos==0u){
    scales[unit]=high/127.0;
    totals[unit]=(total&65535u)+(total>>16u);
  }
  workgroupBarrier();
  if(i<16u){
    let b=g.x*2u+i/8u;
    let f=(i/8u)*32u+pos;
    let p=vec4u(planes[f],planes[f+8u],planes[f+16u],planes[f+24u]);
    if(pos<7u){a.packed[b].bits[pos]=p;}
    else{
      let u=(i/8u)*4u;
      a.packed[b].sign=p;
      a.packed[b].scale=vec4f(scales[u],scales[u+1u],scales[u+2u],scales[u+3u]);
      a.packed[b].total=vec4u(totals[u],totals[u+1u],totals[u+2u],totals[u+3u]);
    }
  }
}

override ROWS:u32=2048u;
override WIDTH:u32=16u;
override MODE:u32=0u;
override INTEGER:bool=false;

fn binaryDot(m:vec4u,b:u32)->f32{
  let positive=m^a.packed[b].sign;
  var dots=countOneBits(positive&a.packed[b].bits[6]);
  dots=(dots<<vec4u(1u))+countOneBits(positive&a.packed[b].bits[5]);
  dots=(dots<<vec4u(1u))+countOneBits(positive&a.packed[b].bits[4]);
  dots=(dots<<vec4u(1u))+countOneBits(positive&a.packed[b].bits[3]);
  dots=(dots<<vec4u(1u))+countOneBits(positive&a.packed[b].bits[2]);
  dots=(dots<<vec4u(1u))+countOneBits(positive&a.packed[b].bits[1]);
  dots=(dots<<vec4u(1u))+countOneBits(positive&a.packed[b].bits[0]);
  let signedSum=vec4i((dots<<vec4u(1u))-a.packed[b].total);
  return dot(vec4f(signedSum),a.packed[b].scale);
}

// A nibble and its complement have opposite signed sums.
@compute @workgroup_size(64)
fn prepareF32(@builtin(global_invocation_id) id:vec3u){
  let j=id.x*4u;
  let v=vec4f(a.x[j],a.x[j+1u],a.x[j+2u],a.x[j+3u]);
  for(var m=0u;m<8u;m++){
    let t=select(-v.xyz,v.xyz,(vec3u(m)&vec3u(1,2,4))!=vec3u(0));
    a.lut[id.x*8u+m]=((t.x+t.y)+t.z)+v.w;
  }
}
fn floatDot(m:vec4u,b:u32)->f32{
  var acc=vec4f(0);
  for(var k=0u;k<8u;k++){
    let signs=m>>(vec4u(k*4u));
    let flip=((signs&vec4u(8))==vec4u(0));
    let lut=(signs&vec4u(7))^select(vec4u(0),vec4u(7),flip);
    let at=(b*256u+k*8u);
    let v=vec4f(a.lut[at+lut.x],a.lut[at+64u+lut.y],a.lut[at+128u+lut.z],a.lut[at+192u+lut.w]);
    acc+=select(v,-v,flip);
  }
  return (acc.x+acc.y)+(acc.z+acc.w);
}

// Two adjacent rows share the activation loads. Each row pair has 4 or
// 16 cooperating threads. Padding the last workgroup must not read beyond
// the odd-sized vocabulary. All invocations participate in the barriers.
override LANES:u32=16u;
var<workgroup> partial:array<vec2f,64>;

fn contribution(row:u32,b:u32)->f32{
  let at=row*WIDTH+b;
  let m=w[at];
  let d=factor(ROWS*WIDTH,at);
  if(INTEGER){return d*binaryDot(m,b);}
  return d*floatDot(m,b);
}
fn put(row:u32,v:f32){
  if(MODE==0u){a.tmp[row]=v;}
  if(MODE==1u){a.hidden[row]+=v;}
  if(MODE==2u){a.logits[row]=v;}
}
@compute @workgroup_size(64)
fn product(@builtin(local_invocation_index) i:u32,@builtin(workgroup_id) g:vec3u){
  // Gate and up share one reduction and feed the next projection directly.
  let pair=(g.x+256u*g.y)*(64u/LANES)+i/LANES;
  let row=select(pair*2u,pair,MODE==3u);
  let other=select(row+1u,row+ROWS/2u,MODE==3u);
  let lane=i%LANES;
  var value=vec2f(0);
  for(var b=lane;b<WIDTH;b+=LANES){
    if(row<ROWS){value.x+=contribution(row,b);}
    if(other<ROWS){value.y+=contribution(other,b);}
  }
  partial[i]=value;
  workgroupBarrier();
  if(LANES==16u){
    if(lane<4u){partial[i]+=partial[i+4u]+partial[i+8u]+partial[i+12u];}
    workgroupBarrier();
  }
  if(lane==0u && row<ROWS){
    let p=partial[i]+partial[i+1u]+partial[i+2u]+partial[i+3u];
    if(MODE==3u){
      a.x[row]=p.x/(1.0+exp(-p.x))*p.y;
    }else{
      put(row,p.x);
      if(other<ROWS){put(other,p.y);}
    }
  }
}
