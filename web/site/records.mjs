// The figures of each model, for the build alone. They are read from the records of the
// repository, which scripts/ wrote from the headers of the GGUF files, and from the scripts
// that fetch the pinned files. build.mjs writes them as files.mjs beside the page, and nobody
// types one. site-models.mjs reads them a second way.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

// Where a publisher serves the files of its repositories.
const HOST = "https://huggingface.co";

// How the page keeps the keys and values of a hybrid on a card: in pages of 4 bits, the comfortable
// mode of the engine. The kernels of the 1.7B take floats alone, and so does a processor.
const KEPT = { dense: "f32", hybrid: "h4" };

// Gives the lines of a record that begin with some fields. Without one the record is worded
// otherwise, and the build stops there.
async function lines(root, name) {
  const rows = (await readFile(join(root, name), "utf8")).split("\n").map((line) => line.split("\t"));
  return (...start) => {
    const found = rows.filter((row) => start.every((field, i) => row[i] === field));
    assert.ok(found.length, `${name}: no line "${start.join(" ")}"`);
    return found;
  };
}

const number = ([row], column) => Number(row[column]);

// A token of context costs the same wherever a record stops, so the page can say what one adds.
function slot(id, costs) {
  const [cost, ...others] = new Set(costs);
  assert.ok(!others.length, `${id}: a token of context costs ${[cost, ...others].join(" or ")} bytes`);
  return cost;
}

// A field of a line of the plan of the card, written name=value.
const field = ([row], name) => Number(row.find((one) => one.startsWith(`${name}=`))?.slice(name.length + 1));

// The pinned files, as the scripts that fetch them name them: repository, revision, file, bytes.
async function pins(root) {
  const [dense, hybrid] = await Promise.all(["scripts/fetch_pinned_model.sh", "scripts/fetch_hybrid_model.sh"]
    .map((name) => readFile(join(root, name), "utf8")));
  const named = (name) => dense.match(new RegExp(`^${name}=(\\S+)$`, "m"))?.[1];
  const [, file, bytes] = dense.match(/"\$weights" "\$weights_revision" (\S+\.gguf) (\d+)/) ?? [];
  const found = new Map([["1.7b", [named("weights"), named("weights_revision"), file, bytes]]]);
  for (const [, id, ...pin] of hybrid.matchAll(/^ +(\w+)\) set -- (\S+) (\w+) \\\n +(\S+\.gguf) (\d+) /gm))
    found.set(id, pin);
  return (id) => {
    const [repository, revision, file, bytes] = found.get(id) ?? [];
    assert.ok(repository && revision && file && bytes, `scripts/: no pinned file for ${id}`);
    return { file, address: `${HOST}/${repository}/resolve/${revision}/${file}`, bytes: Number(bytes) };
  };
}

// What a graphics card takes for a file, from the plan of the engine: its largest buffer apart
// from the keys and values, then at the context of the file the bytes before the first token
// and those of the whole context. In pages, a token takes its share of one in each block.
function card(plan, id, { context, kv, slot }) {
  const floats = plan("context", id, String(context));
  // Two records written apart: the whole context in floats is what its tokens add.
  assert.equal(field(floats, "whole") - field(floats, "fixed"), context * slot, `${id}: the plan of the card is not its slot`);
  const binding = field(plan("limits", id), "binding");
  if (kv === KEPT.dense) return { binding, slot, fixed: field(floats, "fixed"), whole: field(floats, "whole") };
  const pages = plan("pages", id, kv);
  const [fixed, whole] = [field(pages, "fixed"), field(pages, "whole")];
  const share = (field(pages, "bytes") * field(plan("place", id), "blocks")) / field(pages, "step");
  assert.equal(whole - fixed, context * share, `${id}: its pages are not those of its context`);
  return { binding, slot: share, fixed, whole };
}

// The model of the page. It remembers nothing but its KV cache.
async function dense(root, id) {
  const [directory, configuration, memory] = await Promise.all(["reference_directory", "configuration", "memory_plan"]
    .map((name) => lines(root, `fixtures/bonsai-${id}/${name}.tsv`)));
  return {
    bytes: number(directory("file"), 2),
    context: number(configuration("key", "qwen3.context_length"), 3),
    weights: number(memory("item", "weights"), 2) + number(memory("item", "scales"), 2),
    state: 0,
    kv: KEPT.dense,
    slot: slot(id, memory("kv", "F32").map(([, , context, cache]) => cache / context)),
  };
}

async function hybrid(root, id, memory) {
  const configuration = await lines(root, `fixtures/hybrid/configuration_${id}.tsv`);
  // One line for each context, in fields name=value.
  const plans = memory("plan", id).map((row) => Object.fromEntries(row.slice(2).map((field) => {
    const [name, value] = field.split("=");
    return [name, Number(value)];
  })));
  const [{ weights, scales, convolution, recurrent }] = plans;
  return {
    bytes: number(configuration("file"), 2),
    context: number(configuration("key", "qwen35.context_length"), 3),
    weights: weights + scales,
    state: convolution + recurrent,
    kv: KEPT.hybrid,
    slot: slot(id, plans.map((plan) => plan.attention_cache / plan.context)),
  };
}

// For each file: its name, its `address`, its `bytes`, the `context` that it declares, whether
// it can `think`, its `weights` with their scales, the `state` that does not grow, the format
// `kv` of its KV cache and what one token of context takes there, `slot`, then what a graphics
// card takes for it. All in bytes, but the context and the format.
export async function read(root) {
  const [memory, plan, spoken, pinned] = await Promise.all([lines(root, "fixtures/hybrid/memory.tsv"),
    lines(root, "fixtures/hybrid/gpu_plan.tsv"), lines(root, "fixtures/hybrid/conversation_tokens.tsv"), pins(root)]);
  // The files whose chat template lets them think: llama.cpp wrote what they say with it.
  const thinking = new Set(spoken("model").map(([, name]) => name));
  const files = { "1.7b": await dense(root, "1.7b") };
  for (const id of new Set(memory("plan").map(([, name]) => name))) files[id] = await hybrid(root, id, memory);
  for (const [id, figures] of Object.entries(files)) {
    const { file, address, bytes } = pinned(id);
    assert.equal(figures.bytes, bytes, `${id}: its script pins ${bytes} bytes, its record ${figures.bytes}`);
    Object.assign(figures, { file, address, think: thinking.has(file) }, card(plan, id, figures));
    for (const name of ["bytes", "context", "weights", "state", "slot", "binding", "fixed", "whole"])
      assert.ok(Number.isSafeInteger(figures[name]), `${id}: ${name} is ${figures[name]}`);
  }
  return { files };
}
