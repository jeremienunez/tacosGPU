// Build an isolated test worker from scripts/build_web.sh output.
// prompt.mjs adapts row operators, panels.wgsl shares projection loads,
// stripes.wgsl splits KV attention, graph.mjs orders the two phases.
import { readFileSync, writeFileSync, cpSync } from "node:fs";
import { join, resolve } from "node:path";
import { bytes, slots, specialize, between, promptCode } from "./prompt.mjs";
import { attentionSource, recordSource } from "./variants.mjs";
import { adaptiveSource } from "./adaptive.mjs";
import { orderedGraph, orderedProducts } from "./rtx.mjs";
import { kernel } from "./profile/kernels.mjs";

function flag(name) {
  const value = process.env[name] ?? "0";
  if (value !== "0" && value !== "1") throw Error("Invalid " + name);
  return value === "1";
}

const measured = process.env.SHARE_KV === "calibrate";
const architecture = process.env.SHARE_KV === "architecture";
const adaptive = architecture || measured || process.env.SHARE_KV === "auto";
const shared = !adaptive && flag("SHARE_KV");
const fused = flag("FUSE_PACK");
const split = process.env.SPLIT !== "0";
const sync = process.env.ATTENTION_SYNC ?? "original";
if (adaptive && (!split || fused || sync !== "original")) throw Error("Invalid adaptive settings");
if (!["original","scratch","recycle"].includes(sync) ||
    (sync !== "original" && (!split || fused || shared))) throw Error("Invalid sync control");
const dest = resolve(process.argv[2] || "artifacts/prefill");
const source = resolve("artifacts/web");
const span = Number(process.env.SPAN ?? 16);
const profile = process.env.PREFILL_PROFILE ?? "auto";
if (![1, 4, 8, 16].includes(span) || span > slots) throw Error("Invalid shape");
if (!["0", "1"].includes(process.env.SPLIT ?? "1")) throw Error("Invalid split");
const reduction = process.env.RTX_REDUCTION ?? "original";
if (!["original","fma"].includes(reduction) ||
    (reduction === "fma" && (!architecture || profile !== "auto"))) throw Error("Invalid RTX reduction");
if (!["auto", "four"].includes(profile)) throw Error("Invalid profile");
if (profile === "four" && span === 1 && !split) throw Error("Four-lane mode requires the lab graph");
if (!split && (shared || fused)) throw Error("Decode variants require split attention");
if (dest === source || dest.startsWith(source + "/")) throw Error("Use a separate lab directory");
const lab = name => readFileSync(new URL(name, import.meta.url), "utf8");
const gpu = name => readFileSync(join(source, "gpu", name), "utf8");
const state = gpu("state.wgsl");
const products = gpu("products.wgsl");
const prompt = promptCode(state, products, lab("panels.wgsl"));
const attention = between(state, "var<workgroup> scores", "var<workgroup> indices");
const body = sync === "original" ? attentionSource(lab,shared,fused) : kernel(lab,sync).source;
const single = split ? specialize(state,attention,body) : state;
const options = { span, split, promptCode: prompt, decodeCode: single + "\n" + products };
// Pin both phases to four only in a dedicated experiment. The standard
// worker and the F32 path retain their original selection.
let experiment = recordSource(lab("graph.mjs"), shared, fused);
if (adaptive) experiment = adaptiveSource(experiment, specialize(state, attention, lab("shared.wgsl")), architecture);
if (profile === "four") {
  experiment = specialize(experiment,
    "const LANES = prompt ? (lanes === 4 ? 1 : 4) : lanes;", "const LANES = 4;");
}
if (reduction === "fma") {
  const ordered = orderedProducts(products, lab("fma.wgsl"));
  experiment = orderedGraph(experiment, single + "\n" + ordered);
}
const calibration = measured ? await import("./calibration.mjs") : null;
if (measured) experiment = calibration.measuredGraph(experiment);
const graph = specialize(gpu("graph.mjs"), "export async function graph", "async function original") +
  "\nconst { span, split, promptCode, decodeCode }=" + JSON.stringify(options) + ";\n" + experiment;
let generation = specialize(gpu("generation.mjs"),
  "for (let i = 0; i < count; i++) ops.record(pass, tables, !!reader, stats);",
  `if (reader || !ops.span) {
      for (let i = 0; i < count; i++) ops.record(pass, tables, !!reader, stats, input+start+i);
    } else {
      ops.record(pass, tables, false, stats, start+1, count);
    }`);
generation = specialize(generation,
  "for (let pos = base; pos < end; pos += batch)\n              encode(Math.min(batch, end - pos), 0, 0, null);",
  `const width = ops.span || batch;
            for (let pos = base; pos < end; pos += width)
              encode(Math.min(width, end - pos), 0, pos, null);`);
generation = specialize(generation, "const memory = await checked",
  "if (wasm.gpu_arena() < " + bytes + ") throw new GPUFailure('InsufficientMemory');\n  const memory = await checked");
if (measured) generation = calibration.measuredRuntime(generation);
cpSync(source, dest, { recursive: true });
if (measured) writeFileSync(join(dest,"gpu","tables.mjs"),calibration.measuredTables(gpu("tables.mjs")));
writeFileSync(join(dest,"gpu","generation.mjs"),generation);
writeFileSync(join(dest,"gpu","graph.mjs"),graph);
