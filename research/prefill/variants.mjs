// Specialize just the split attention path. The default experiment stays
// byte-identical. Both passes use the same 130-float scratch record.
import { specialize } from "./prompt.mjs";

export function attentionSource(lab, shared, fused) {
  const stripes = lab("stripes.wgsl");
  const marker = "@compute @workgroup_size(128)\nfn combine(";
  const [first, second, extra] = stripes.split(marker);
  if (!first || !second || extra !== undefined) throw Error("Missing combine boundary");
  return (shared ? lab("shared.wgsl") : first) + (fused ? lab("pack.wgsl") : marker + second);
}

export function recordSource(graph, shared, fused) {
  if (shared) {
    graph = specialize(graph, 'run("attention", 16, Math.ceil(length/32))',
      'run("attention", 8, Math.ceil(length/32))');
  }
  if (fused) {
    // All other quantization dispatches, including prompt panels, remain.
    graph = specialize(graph, 'run("quantize", 8);\n      pass.setBindGroup(0, layer[1]);',
      'if (prompt) run("quantize", 8);\n      pass.setBindGroup(0, layer[1]);');
  }
  return graph;
}
