// Pinned Qwen3.5 byte-level vocabulary for decoding local benchmark output.
// The caller supplies ids prepared with the exact GGUF's native chat template.
const offsets={"4":71058,"9":73084,"27":128269};
export async function decoder(file, size) {
  const offset=offsets[size];
  if (!Number.isSafeInteger(offset)) throw Error("Unknown tokenizer");
  const buffer=await file.slice(offset,offset+6*1024*1024).arrayBuffer();
  const v=new DataView(buffer);
  if (v.getUint32(0,true)!==9||v.getUint32(4,true)!==8||v.getBigUint64(8,true)!==248320n) {
    throw Error("Invalid token table");
  }
  const offsetsById=new Uint32Array(248321);
  let p=16;
  for(let id=0;id<248320;id++){
    const length=Number(v.getBigUint64(p,true));
    if(length>65536||p+8+length>buffer.byteLength) throw Error("Invalid piece");
    offsetsById[id]=p+8;
    p+=length+8;
  }
  offsetsById[248320]=p+8;
  const bytes=new Map();
  let extra=256;
  for(let k=0;k<256;k++) {
    const direct=(k>=33&&k<=126)||(k>=161&&k<=172)||(k>=174);
    bytes.set(String.fromCodePoint(direct?k:extra++),k);
  }
  const utf8=new TextDecoder();
  return ids=>{
    const out=[];
    for (const id of ids) {
      if(!Number.isInteger(id)||id<0||id>=248320)throw Error("Invalid token");
      const at=offsetsById[id];
      const piece=new Uint8Array(buffer,at,offsetsById[id+1]-at-8);
      for (const c of utf8.decode(piece)) {
        if (bytes.has(c)) out.push(bytes.get(c));
        else out.push(...new TextEncoder().encode(c));
      }
    }
    return utf8.decode(Uint8Array.from(out));
  };
}
