// Keep dot values and scale factors separate until the ordered sum.
var<workgroup> coeff:array<vec2f,192>;
fn storeTerms(index:u32,row:u32,other:u32,b:u32){
  var scale=vec2f(0);
  var v=vec2f(0);
  if(row<ROWS){
    let at=row*WIDTH+b;
    scale.x=factor(ROWS*WIDTH,at);
    v.x=binaryDot(w[at],b);
  }
  if(other<ROWS){
    let at=other*WIDTH+b;
    scale.y=factor(ROWS*WIDTH,at);
    v.y=binaryDot(w[at],b);
  }
  coeff[index]=scale;
  partial[index]=v;
}
fn accumulate(index:u32,v:vec2f)->vec2f{
  return fma(coeff[index],partial[index],v);
}

@compute @workgroup_size(64)
fn product(@builtin(local_invocation_index) i:u32,@builtin(workgroup_id) g:vec3u){
  let pair=(g.x+256u*g.y)*4u+i/16u;
  let row=select(pair*2u,pair,MODE==3u);
  let other=select(row+1u,row+ROWS/2u,MODE==3u);
  let lane=i%16u;
  storeTerms(i,row,other,lane);
  if(WIDTH==48u){
    storeTerms(i+64u,row,other,lane+16u);
    storeTerms(i+128u,row,other,lane+32u);
  }
  workgroupBarrier();
  if(lane<4u){
    var p=accumulate(i,vec2f(0));
    p=accumulate(i+4u,p);
    p=accumulate(i+8u,p);
    p=accumulate(i+12u,p);
    if(WIDTH==48u){
      p=accumulate(i+64u,p);
      p=accumulate(i+68u,p);
      p=accumulate(i+72u,p);
      p=accumulate(i+76u,p);
      p=accumulate(i+128u,p);
      p=accumulate(i+132u,p);
      p=accumulate(i+136u,p);
      p=accumulate(i+140u,p);
    }
    partial[i]=p;
  }
  workgroupBarrier();
