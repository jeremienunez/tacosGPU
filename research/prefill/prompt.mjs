// Specialize the pinned decoder's row operators for a group of known
// positions. This second module binds the same arena, before logits exist.
export const slots = 16;
export const bytes = 2064 + slots * (2048 * 4 + 6144 * 4 + 48 * 160);
export function between(src, first, last) {
  const start = src.indexOf(first);
  const end = src.indexOf(last, start);
  if (start < 0 || end < 0) throw Error("Unexpected shader layout");
  return src.slice(start, end);
}
export function specialize(src, match, replacement) {
  const parts = src.split(match);
  if (parts.length !== 2) throw Error("Expected one " + match);
  return parts[0] + replacement + parts[1];
}

export function promptCode(state, products, kernel) {
  // QKV occupies the last 4096 entries of x until attention completes.
  // The attention output uses x[0..2048], then SwiGLU takes the full row.
  const row = specialize(between(state, "  hidden:", "  lut:"), "  tmp: array<f32,4096>,", "");
  const header = between(state, "struct Planes", "struct State") +
    "struct Row {\n" + row + "}\n" +
    between(state, "struct State", "  hidden:") +
    "  widthZ:u32, rows:array<Row," + slots + ">,\n}\nvar<private> slot:u32;\n";
  const ops = between(state, "@group(0)", "var<workgroup> indices");
  const quant = between(products, "var<workgroup> maxima", "// A nibble");
  let s = (vectorize(ops) + quant)
    .replaceAll("a.tmp[", "a.x[2048u+")
    .replaceAll(/a\.(hidden|x|packed)\[/g, "a.rows[slot].$1[")
    .replaceAll("a.pos", "(a.pos+slot)");
  // All non-product kernels dispatch one z plane per valid position.
  s = specialize(s, "id: vec3u) {", "id: vec3u, @builtin(num_workgroups) grid:vec3u) {\n" +
    "  slot=id.z; if(id.x==0u && slot==0u){a.widthZ=grid.z;}");
  s = specialize(s, "i:u32){norm(i,0u);", "i:u32,@builtin(workgroup_id) g:vec3u){slot=g.z;norm(i,0u);");
  s = specialize(s, "i:u32){norm(i,2304u);", "i:u32,@builtin(workgroup_id) g:vec3u){slot=g.z;norm(i,2304u);");
  s = specialize(s, "let j=g.x*128u+i;", "slot=g.z; let j=g.x*128u+i;");
  s = specialize(s, "let h=group.x;", "slot=group.z; let h=group.x;");
  s = specialize(s, "let j=(g.x*64u+i)*4u;", "slot=g.z; let j=(g.x*64u+i)*4u;");
  // Pass the activation index explicitly in the tiled product.
  s = specialize(s, "fn binaryDot(m:vec4u,b:u32)", "fn binaryDot(m:vec4u,b:u32,slot:u32)");
  return header + s + kernel + "\n@compute @workgroup_size(1) fn advance(){a.pos+=a.widthZ;}\n";
}

// Short independent sums expose parallel reads for Xe-LPG. Keep the
// original causal bounds, including the final one to three V rows.
function vectorize(s) {
  function groups(count, body) {
    return Array.from({ length: count }, (_, n) => {
      const four = f => "vec4f(" + [0,1,2,3].map(i => f(4*n+i)).join(",") + ")";
      return "      acc+=" + body(four) + ";";
    }).join("\n");
  }
  const keys = groups(8, four => four(i => `query[j+${i}u]`) + "*" +
    four(i => `kv[stripe+(j+${i}u)*32u]`));
  const values = groups(4, four => four(i => `scores[k+${i}u]`) + "*" +
    four(i => `kv[first+(k+${i}u)*128u]`));
  const q = between(s, "    var s=0.0;", "    s*=");
  const v = between(s, "  var v=0.0;", "  a.x[h");
  s = specialize(s, q, `    let stripe=(k>>5u)*32768u+(k&31u)+base*32u;
    var acc=vec4f(0.0);
    for(var j=0u;j<128u;j+=32u){
${keys}
    }
    var s=(acc.x+acc.y)+(acc.z+acc.w);
`);
  return specialize(s, v, `  var acc=vec4f(0.0);
  var k=0u;
  let first=524288u+base*512u+i;
  for(;k+16u<=n;k+=16u){
${values}
  }
  var v=(acc.x+acc.y)+(acc.z+acc.w);
  for(;k<n;k++){v+=scores[k]*kv[first+k*128u];}
`);
}
