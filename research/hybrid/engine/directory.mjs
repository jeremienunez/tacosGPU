// Pinned PTQ1_0 files only. Read the GGUF directory on the host.
// All offsets are absolute numbers, including those beyond 4 GiB.
import {createHash} from "node:crypto";
import {createReadStream,readFileSync} from "node:fs";

const span=4*1024*1024;
const sizes={
  4:[2560,9216,32,32,512,16],
  9:[4096,12288,32,32,4096,16],
  27:[5120,17408,64,48,1024,24],
};
function requireOk(ok){if(!ok) throw Error("Incompatible hybrid GGUF");}

export function header(b,size,total) {
  requireOk(Object.hasOwn(sizes,size) && b.length<=3*span && Number.isSafeInteger(total));
  const [width,ff,layers,heads,block,queries]=sizes[size];
  let p=0;
  function take(n) {
    requireOk(Number.isSafeInteger(n)&&n>=0&&p+n<=b.length);
    p+=n;return p-n;
  }
  const u32=()=>b.readUInt32LE(take(4));
  const u64=()=>{const n=Number(b.readBigUInt64LE(take(8)));requireOk(Number.isSafeInteger(n));return n;};
  const text=()=>{const n=u64();return b.toString("utf8",take(n),p);};
  requireOk(u32()===0x46554747 && u32()===3);
  const nt=u64(),nm=u64();
  requireOk(nt===(size==="4"?426:size==="9"?427:851) && nm<256);
  const meta=new Map();
  for(let i=0;i<nm;i++) {
    const key=text(),type=u32();
    requireOk(!meta.has(key));
    let val;
    if(type===4) val=u32();
    else if(type===6) val=b.readFloatLE(take(4));
    else if(type===7) val=b[take(1)];
    else if(type===8) val=text();
    else if(type===9) {
      const t=u32(),len=u64();
      requireOk(len<=1000000);
      if(t===8){for(let j=0;j<len;j++) take(u64());}
      else if(key.startsWith("prism.hadamard.sign_")){
        requireOk((t===4||t===5)&&len<=32768);
        val=Array.from({length:len},()=>b.readInt32LE(take(4)));
      } else take(len*[1,1,2,2,4,4,4,1,0,0,8,8,8][t]);
    } else take([1,1,2,2,4,4,4,1,0,0,8,8,8][type]);
    meta.set(key,val);
  }
  const had=k=>meta.get('prism.hadamard.'+k);
  requireOk(had('block_size')===block && had('gdn_v_grouped')===1);
  const signs={},vectors=had('sign_values');let at=0;
  for(const n of had('sign_widths')){
    requireOk([width,ff,heads*128].includes(n)&&!signs[n]&&n%block===0);
    signs[n]=vectors.slice(at,at+n);at+=n;
  }
  requireOk(at===vectors.length&&vectors.every(i=>i===1||i===-1));
  for (const n of [width,ff,heads*128])requireOk(signs[n]?.length===n);
  const directory=new Map();
  for(let i=0;i<nt;i++){
    const name=text(),rank=u32();
    requireOk((rank===1||rank===2)&&!directory.has(name));
    const cols=u64(),rows=rank===2?u64():1,type=u32(),offset=u64();
    const length=cols*rows*(type===0?4:28/128);
    requireOk((type===0||type===143)&&Number.isSafeInteger(length)&&length>0);
    directory.set(name,{name,cols,rows,type,offset,length});
  }
  const first=Math.ceil(p/32)*32;
  let end=first;
  const tensors=[...directory.values()].sort((a,b)=>a.offset-b.offset);
  for(const t of tensors) {
    t.offset+=first;
    requireOk(t.offset>=end && t.offset%32===0 && t.offset+t.length<=total);
    end=t.offset+t.length;
  }
  requireOk(total-end<32);
  return {size,width,ff,layers,heads,block,queries,signs,tensors};
}

export async function inspect(file,ref,size){
  const hash=createHash("sha256"),parts=[],checks=[];
  let bytes=0;
  for await (const chunk of createReadStream(file,{highWaterMark:span})){
    if(bytes<3*span) parts.push(chunk);
    bytes+=chunk.length;
    requireOk(bytes<=ref.bytes);
    hash.update(chunk);
    checks.push(createHash("sha256").update(chunk).digest("hex"));
  }
  requireOk(bytes===ref.bytes && hash.digest('hex')===ref.sha256);
  return {...header(Buffer.concat(parts),String(size),bytes),checks,bytes,span};
}
