// The figures of each model, for the build alone. They are read from the records of the
// repository, which scripts/ wrote from the headers of the GGUF files. build.mjs writes them
// as files.mjs beside the page, and nobody types one. site-models.mjs reads them a second way.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

// Weights in one block of a format, and the bytes of that block.
const BLOCKS = { F32: [1, 4], Q1_0: [128, 18], PTQ1_0: [128, 28] };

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

const largest = (tensors) => Math.max(...tensors.map(([, name, type, shape]) => {
  assert.ok(BLOCKS[type], `${name}: unknown format ${type}`);
  const [weights, bytes] = BLOCKS[type];
  const [columns, rows = 1] = shape.split("x").map(Number);
  return ((columns * rows) / weights) * bytes;
}));

// The model of the page. It remembers nothing but its KV cache.
async function dense(root, id) {
  const [directory, configuration, memory] = await Promise.all(["reference_directory", "configuration", "memory_plan"]
    .map((name) => lines(root, `fixtures/bonsai-${id}/${name}.tsv`)));
  return {
    bytes: number(directory("file"), 2),
    context: number(configuration("key", "qwen3.context_length"), 3),
    weights: number(memory("item", "weights"), 2) + number(memory("item", "scales"), 2),
    state: 0,
    slot: slot(id, memory("kv", "F32").map(([, , context, cache]) => cache / context)),
    table: largest(configuration("tensor")),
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
    slot: slot(id, plans.map((plan) => plan.attention_cache / plan.context)),
    table: largest(configuration("tensor")),
  };
}

// What the engine holds on a graphics card for the model of the page, at the context of its
// kernels. The engine says it with an answer. Until then the page has the documented plan.
async function card(root) {
  const name = "docs/WEBGPU_GENERATION.md";
  const total = (await readFile(join(root, name), "utf8")).match(/^\| Total \| ([\d,]+) \|$/m);
  assert.ok(total, `${name}: no total of the device buffers`);
  return Number(total[1].replaceAll(",", ""));
}

// For each file: its `bytes`, the `context` that it declares, its `weights` with their scales,
// the `state` that does not grow, the F32 KV cache of one token of context, `slot`, and its
// largest `table`. All in bytes, but the context. Then the plan of the graphics card.
export async function read(root) {
  const memory = await lines(root, "fixtures/hybrid/memory.tsv");
  const files = { "1.7b": await dense(root, "1.7b") };
  for (const id of new Set(memory("plan").map(([, name]) => name))) files[id] = await hybrid(root, id, memory);
  for (const [id, figures] of Object.entries(files))
    for (const [name, value] of Object.entries(figures)) assert.ok(Number.isSafeInteger(value), `${id}: ${name} is ${value}`);
  return { files, plan: await card(root) };
}
