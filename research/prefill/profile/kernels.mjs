// The first three paths keep exactly one group per Q head. Reusing dots
// without changing the fence count separates storage placement from sync.
import { specialize } from "../prompt.mjs";
import { attentionSource } from "../variants.mjs";

export const names = ["original", "scratch", "recycle", "twin", "shared"];

export function kernel(lab, name) {
  if (!names.includes(name)) throw Error("Unknown attention kernel");
  const shared = name === "shared";
  const twin = name === "twin";
  let source = attentionSource(lab, shared, false);
  if (!shared && name !== "original") {
    // All reads of the dot products finish before the maximum scan.
    // Replacing weights in a different array leaves the scores read-only.
    const update = "if(i<32u){local[i]=exp(local[i]-high);}";
    const parts = source.split(update);
    if (parts.length !== 2) throw Error("Missing softmax boundary");
    const start = name === "scratch" ? parts[0] :
      specialize(parts[0], "high=max(high,local[j]);}\n  workgroupBarrier();",
        "high=max(high,local[j]);}");
    source = start + update.replace("local[i]=", "dots[i]=") +
      parts[1].replaceAll("local[", "dots[");
  }
  if (twin) {
    // Two independent 128-thread cohorts. Deliberately keep both reads of
    // K and V in the program, without assuming independent DRAM transfers.
    source = specialize(source, "dots: array<f32,128>", "dots: array<f32,256>");
    source = specialize(source, "local: array<f32,32>", "local: array<f32,64>");
    source = specialize(source, "@workgroup_size(128)\nfn attention",
      "@workgroup_size(256)\nfn attention");
    source = specialize(source, "i:u32) {\n  let h=g.x;", `thread:u32) {
  let index=thread/128u;
  let i=thread%128u;
  let h=g.x*2u+index;`);
    source = source.replaceAll("dots[", "dots[index*128u+").replaceAll("local[", "local[index*32u+");
  }
  return { name, source, groups: shared || twin ? 8 : 16, lanes: twin ? 256 : 128,
    barriers: (source.match(/workgroupBarrier\(\)/g) ?? []).length };
}

export function rotate(values, round) {
  const offset = round % values.length;
  return values.slice(offset).concat(values.slice(0, offset));
}

export function elapsedUs(begin, end, repeats) {
  const ns = end - begin;
  if (ns <= 0n || ns > BigInt(Number.MAX_SAFE_INTEGER) || !Number.isSafeInteger(repeats) || repeats < 1)
    throw Error("Invalid GPU timing");
  return Number(ns) / (1000 * repeats);
}
