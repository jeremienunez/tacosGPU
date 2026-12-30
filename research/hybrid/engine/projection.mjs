import {sumTree} from "./kernel.mjs";

const scale=`fn gain(i:u32)->f32{
  let pair=unpack2x16float(scales[i/2u]);
  return pair[i%2u];
}`;

// A PTQ block has four positive and four negative 32-bit words.
export function lookup(kernel,width){
  return kernel("embedding","state:u32 signs:u32 scales:u32 +output",128,`
    let x=id.x;
    let index=state[4u+state[0]]*${width}u+x;
    let block=index/128u;
    let word=block*8u+(x/32u)%4u;
    let bit=x%32u;
    let plus=(signs[word]>>bit)&1u;
    let minus=(signs[word+4u]>>bit)&1u;
    output[x]=(f32(plus)-f32(minus))*gain(block);
  `,scale);
}

export function normalize(kernel,width) {
  return kernel("rms","x gamma +y",128,`
    var norm=0.0;
    for(var i=t;i<${width}u;i+=128u){norm+=x[i]*x[i];}
    s[t]=norm;
    ${sumTree(128)}
    let r=inverseSqrt(s[0]/${width}.0+1e-6);
    for(var i=t;i<${width}u;i+=128u){y[i]=x[i]*r*gamma[i];}
  `,"var<workgroup> s:array<f32,128>;");
}

// Normalized Sylvester transform. Input signs for projections, output
// signs for inverse embeddings. Exactly one writer per butterfly pair.
export function rotate(kernel,n,inverse) {
  return kernel(inverse?"inverse":"rotate","x mask +y",256,`
    let base=g.x*${n}u;
    for(var i=t;i<${n}u;i+=256u){
      a[i]=x[base+i]${inverse?"":"*mask[base+i]"};
    }
    workgroupBarrier();
    for(var step=1u;step<${n}u;step*=2u){
      for(var j=t;j<${n/2}u;j+=256u){
        let lo=j+(j/step)*step;
        let hi=lo+step;
        let left=a[lo];let right=a[hi];
        a[lo]=left+right;a[hi]=left-right;
      }
      workgroupBarrier();
    }
    for(var i=t;i<${n}u;i+=256u){
      y[base+i]=a[i]*${1/Math.sqrt(n)}${inverse?"*mask[base+i]":""};
    }
  `,"var<workgroup> a:array<f32,"+n+">;");
}

// Symmetric per-32 activation quantization. Store sign and seven
// magnitude planes transposed across the four units of a block.
export function quant(kernel){
  return kernel("int8","x +planes:u32",16,`
    let i=id.x;
    let base=i*32u;
    var peak=0.0;
    var q:array<u32,8>;
    for(var j=0u;j<32u;j++){peak=max(peak,abs(x[base+j]));}
    let scale=select(0.0,127.0/peak,peak>0.0);
    for(var j=0u;j<32u;j++){
      let v=x[base+j];
      let m=min(127u,u32(round(abs(v)*scale)));
      q[7]|=select(0u,1u<<j,v<0.0);
      for(var bit=0u;bit<7u;bit++){q[bit]|=((m>>bit)&1u)<<j;}
    }
    let off=(i/4u)*9u;
    for(var bit=0u;bit<8u;bit++){planes[(off+bit)*4u+i%4u]=q[bit];}
    planes[(off+8u)*4u+i%4u]=bitcast<u32>(peak/127.0);
  `);
}

export function product(kernel,width,add=false) {
  const blocks=width/128;
  return kernel("ternary "+width,"planes:vec4u signs:vec4u scales:u32 +y",128,`
    let row=(g.x+g.y*32768u)*8u+t/16u;
    let lane=t%16u;
    var acc=0.0;
    for(var j=lane;j<${blocks}u;j+=16u){
      let cell=row*${blocks}u+j;
      let p=signs[cell*2u];let m=signs[cell*2u+1u];
      let sgn=planes[j*9u+7u];
      let positive=(p & ~sgn)|(m & sgn);
      let negative=(m & ~sgn)|(p & sgn);
      var dot4=vec4i(0);
      for(var bit=0u;bit<7u;bit++){
        let v=planes[j*9u+bit];
        let count=vec4i(countOneBits(positive&v))-vec4i(countOneBits(negative&v));
        dot4+=count<<vec4u(bit);
      }
      let part=vec4f(dot4)*bitcast<vec4f>(planes[j*9u+8u]);
      acc+=(part.x+part.y+part.z+part.w)*gain(cell);
    }
    sums[t]=acc;
    workgroupBarrier();
    if(lane==0u){
      var v=0.0;
      for(var j=0u;j<16u;j++){v+=sums[t+j];}
      y[row]${add?"+":""}=v;
    }
  `,scale+"\nvar<workgroup> sums:array<f32,128>;");
}
