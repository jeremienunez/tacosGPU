// Two weight rows across four consecutive activations. One load of
// the signs and scale serves all four. Extra tail lanes never write.
override LANES:u32=4u;
var<workgroup> left:array<vec4f,64>;
var<workgroup> right:array<vec4f,64>;

fn panel(row:u32,b:u32,first:u32)->vec4f {
  let at=row*WIDTH+b;
  let m=w[at];
  let d=factor(ROWS*WIDTH,at);
  let last=a.widthZ-1u;
  return d*vec4f(binaryDot(m,b,first),
                 binaryDot(m,b,min(first+1u,last)),
                 binaryDot(m,b,min(first+2u,last)),
                 binaryDot(m,b,min(first+3u,last)));
}

@compute @workgroup_size(64)
fn product(@builtin(local_invocation_index) i:u32,@builtin(workgroup_id) g:vec3u){
  let pair=(g.x+256u*g.y)*(64u/LANES)+i/LANES;
  let row=select(pair*2u,pair,MODE==3u);
  let other=select(row+1u,row+ROWS/2u,MODE==3u);
  let lane=i%LANES;
  let first=g.z*4u;
  var x=vec4f(0.0);
  var y=vec4f(0.0);
  for(var b=lane;b<WIDTH;b+=LANES){
    x+=panel(row,b,first);
    y+=panel(other,b,first);
  }
  // The host chooses four lanes on NVIDIA and one on Xe-LPG.
  // A single lane sums the row directly, without a shared reduction.
  if(LANES==4u){
    left[i]=x;
    right[i]=y;
    workgroupBarrier();
    if(lane!=0u){return;}
    x=left[i]+left[i+1u]+left[i+2u]+left[i+3u];
    y=right[i]+right[i+1u]+right[i+2u]+right[i+3u];
  }
  for(var k=0u;k<4u && first+k<a.widthZ;k++){
    let t=first+k;
    if(MODE==0u){
      a.rows[t].x[2048u+row]=x[k];
      a.rows[t].x[2048u+other]=y[k];
    }else if(MODE==1u){
      a.rows[t].hidden[row]+=x[k];
      a.rows[t].hidden[other]+=y[k];
    }else{
      a.rows[t].x[row]=x[k]/(1.0+exp(-x[k]))*y[k];
    }
  }
}
