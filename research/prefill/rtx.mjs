// Opt in only at build time. Select a single decode module at graph setup.
import { between, specialize } from "./prompt.mjs";

function orderedOn(info) {
  return info?.isFallbackAdapter === false &&
    info.vendor === "nvidia" && info.architecture === "blackwell";
}

export function orderedProducts(source, body) {
  const product = between(source,"@compute @workgroup_size(64)\nfn product(","  if(lane==0u && row<ROWS)");
  // Store two scales in xy and the unscaled dots in zw. After the
  // first barrier each leader may reuse its own xy for the result.
  const layout = specialize(source,"partial:array<vec2f,64>","partial:array<vec4f,192>");
  const code = specialize(layout,
    "let p=partial[i]+partial[i+1u]+partial[i+2u]+partial[i+3u];",
    "let p=partial[i].xy+partial[i+1u].xy+partial[i+2u].xy+partial[i+3u].xy;");
  return specialize(code, product, body);
}

export function orderedGraph(source, code) {
  const before = "const [decode, prefix] = await Promise.all([compile(decodeCode, false),";
  const prepare = `const ordered = orderedOn(device.adapterInfo);
  const [decode, prefix] = await Promise.all([compile(ordered ? ${JSON.stringify(code)} : decodeCode, false),`;
  source = specialize(source, before, prepare);
  source = specialize(source,"stats.attentionMode = extra.mode;",
    'stats.projectionReduction = ordered ? "fma" : "original";\n      stats.attentionMode = extra.mode;');
  return orderedOn.toString() + "\n" + source;
}
