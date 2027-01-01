// What the page says of the models, under Node: which files the engine admits and what runs
// each one today, then their figures against the records of these files.
// site-browser.mjs reads the same on the page in Chrome.
import assert from "node:assert/strict";
import { cp, mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const site = resolve(process.env.TACOSGPU_SITE ?? join(root, "artifacts/site"));
const load = (name) => import(pathToFileURL(`${site}/${name}`));
const text = (name) => readFile(join(root, name), "utf8");
const whole = (digits) => Number(digits.replace(/[_,]/g, ""));
const english = (value) => value.toLocaleString("en");

// The files that the command line admits, each with the length of what comes before its
// tensors, and the only one that the web module takes.
const admitted = [...(await text("crates/tacosgpu-cli/src/admitted.rs"))
  .matchAll(/name: "(Ternary-(.+)-PTQ1_0\.gguf)",\s+size: ([\d_]+),\s+directory: ([\d_]+),/g)]
  .map(([, file, name, size, directory]) => ({ file, name: name.replaceAll("-", " "), bytes: whole(size), directory: whole(directory) }));
// The file that the processor serves, in the list of the module.
const [, dense, denseBytes] = (await text("crates/tacosgpu-web/src/file/admitted.rs"))
  .match(/DENSE: Admitted = [^}]*?name: "([^"]+)",\s+size: ([\d_]+)/);
const here = whole(denseBytes);

test("W105 · each file that the engine admits is listed once, with what runs it today", async () => {
  const { fit, models, pick } = await load("models.mjs");
  assert.deepEqual(models.map(({ bytes }) => bytes), [here, ...admitted.map(({ bytes }) => bytes)].sort((a, b) => a - b));
  for (const { name, bytes } of admitted) assert.equal(models.find((model) => model.bytes === bytes).name, name);
  const gpu = { software: false, binding: 2 ** 31 };
  const devices = [{ gpu, memory: 32 }, { gpu: null, memory: null }, { gpu, memory: 8, mobile: true }, { gpu, memory: 32, saveData: true }];
  for (const device of devices) {
    for (const model of models) {
      const { fits, why } = fit(model, device);
      assert.equal(fits, model.bytes === here ? "yes" : "no", model.name);
      assert.match(why, model.bytes === here ? /^runs here/ : /^command line only/, model.name);
    }
    const auto = pick(device);
    assert.equal(auto.model.bytes, here);
    assert.match(auto.why, /the only one that runs here/);
  }
});

// A second reading of the records, that shares no code with the build and takes other lines
// wherever they exist: the dimensions of a file rather than the plan made from them.
const F32 = 4;
// A card takes the signs of a ternary table apart: 32 bytes for each block of 128 values.
const SIGNS = { weights: 128, bytes: 32 };
async function recorded(id) {
  const first = id === "1.7b";
  const keys = Object.fromEntries([...(await text(first ? "fixtures/bonsai-1.7b/configuration.tsv" : `fixtures/hybrid/configuration_${id}.tsv`))
    .matchAll(/^key\tqwen\d+\.([\w.]+)\tUINT32\t(\d+)$/gm)].map(([, key, value]) => [key, Number(value)]));
  // One block in so many keeps a cache. The others keep a state that does not grow.
  const cached = keys.block_count / (keys.full_attention_interval ?? 1);
  // The plan of the card at the context of the file, read as one line of text.
  const [, fixed, all] = (await text("fixtures/hybrid/gpu_plan.tsv"))
    .match(new RegExp(`^context\t${id}\t${keys.context_length}\t.*\tfixed=(\\d+)\twhole=(\\d+)$`, "m"));
  const common = { context: keys.context_length, fixed: Number(fixed), whole: Number(all), think: !first,
    slot: cached * 2 * keys["attention.head_count_kv"] * keys["attention.key_length"] * F32 };
  if (first) {
    const directory = await text("fixtures/bonsai-1.7b/reference_directory.tsv");
    // Its largest tensor is the largest buffer of the card: signs and scales go in one.
    return { file: dense, bytes: here, ...common, weights: whole(directory.match(/tensor_bytes=(\d+)/)[1]), state: 0,
      binding: Math.max(...[...directory.matchAll(/^tensor\t[^\t]+\t[^\t]+\t[^\t]+\t\d+\t(\d+)/gm)].map(([, bytes]) => whole(bytes))) };
  }
  const { file, bytes, directory } = admitted.find(({ name }) => name.toLowerCase().endsWith(` ${id}`));
  const [, convolution, recurrent] = (await text("fixtures/hybrid/memory.tsv"))
    .match(new RegExp(`^plan\t${id}\tcontext=8192\t.*\tconvolution=(\\d+)\trecurrent=(\\d+)\t`, "m"));
  // The largest table of a hybrid is the one of its tokens.
  const [, columns, rows] = (await text(`fixtures/hybrid/configuration_${id}.tsv`)).match(/^tensor\ttoken_embd\.weight\tPTQ1_0\t(\d+)x(\d+)$/m);
  return { file, bytes, ...common, weights: bytes - directory, state: whole(convolution) + whole(recurrent),
    binding: (columns * rows * SIGNS.bytes) / SIGNS.weights };
}

// The address of a file names the repository and the revision that its script pins before it.
const scripts = (await text("scripts/fetch_pinned_model.sh")) + (await text("scripts/fetch_hybrid_model.sh"));
function pinned(address, { file, bytes }) {
  const [, repository, revision] = address.match(new RegExp(`^https://huggingface\\.co/(prism-ml/[\\w.-]+)/resolve/([0-9a-f]{40})/${file}$`));
  assert.match(scripts, new RegExp(`${repository} ${revision} \\\\\n +${file} ${bytes} |` +
    `weights=${repository}\nweights_revision=${revision}[^]*"\\$weights_revision" ${file} ${bytes} `), file);
}

test("W106 · the figures of each model are those of its file", async () => {
  const { files } = await load("files.mjs");
  const { models } = await load("models.mjs");
  assert.deepEqual(Object.keys(files), models.map(({ id }) => id));
  for (const [id, { address, ...figures }] of Object.entries(files)) {
    assert.deepEqual({ id, ...figures }, { id, ...(await recorded(id)) });
    pinned(address, figures);
  }
});

// The page takes the plan of a graphics card from a table of the documentation, and the test of
// the plan, in Rust, holds the engine to the same total. The binaries that the page serves are
// asked which files they take.
test("W106 · the plan shown is the one of the engine, and its files are those of the page", async () => {
  const { files, plan } = await load("files.mjs");
  const { NOW } = await load("chat/engine.mjs");
  const [table] = (await text("docs/WEBGPU_GENERATION.md")).split("| Device buffers | Bytes |")[1].split("\n\n");
  const buffers = [...table.matchAll(/^\| ([^|]+) \| ([\d,]+) \|$/gm)].filter(([, name]) => name !== "Total");
  assert.equal(buffers.reduce((sum, [, , bytes]) => sum + whole(bytes), 0), plan);
  assert.equal(whole(buffers.find(([, name]) => name.startsWith("Keys and values"))[2]), NOW.context * files["1.7b"].slot);
  const engine = await text("crates/tacosgpu-web/tests/resident.rs");
  assert.equal(whole(engine.match(/const WHOLE: u64 = ([\d_]+);/)[1]), plan);
  const [card, processor] = await Promise.all(["webgpu", "simd"].map(async (name) => {
    const module = await WebAssembly.compile(await readFile(`${site}/engine/${name}.wasm`));
    const given = {};
    for (const item of WebAssembly.Module.imports(module)) (given[item.module] ??= {})[item.name] = () => assert.fail("nothing was asked");
    return (await WebAssembly.instantiate(module, given)).exports;
  }));
  for (const [id, { bytes }] of Object.entries(files)) {
    for (const size of [bytes - 1, bytes, bytes + 1]) {
      assert.equal(card.takes(BigInt(size)), Number(size === bytes), id);
      assert.equal(processor.takes(BigInt(size)), Number(size === bytes && bytes === here), id);
    }
  }
});

test("W106 · a record that changes is followed, and one that contradicts itself is refused", async (t) => {
  const { read } = await import(pathToFileURL(join(root, "web/site/records.mjs")));
  const work = await mkdtemp(join(tmpdir(), "records-"));
  t.after(() => rm(work, { recursive: true }));
  const [keys, memory, plan, card] = ["fixtures/hybrid/configuration_2b.tsv", "fixtures/hybrid/memory.tsv",
    "fixtures/hybrid/gpu_plan.tsv", "docs/WEBGPU_GENERATION.md"];
  const [script, revision] = ["scripts/fetch_hybrid_model.sh", "a6032a5089ac27e96be3a80c7b42d1ad0bd89887"];
  for (const name of ["fixtures/bonsai-1.7b", "fixtures/hybrid", card, "scripts/fetch_pinned_model.sh", script])
    await cp(join(root, name), join(work, name), { recursive: true });
  const change = async (name, from, to) => {
    const before = await text(name);
    assert.ok(before.includes(from), `${name}: ${from}`);
    await writeFile(join(work, name), before.replace(from, to));
    return () => writeFile(join(work, name), before);
  };
  const today = await read(root);
  const built = await load("files.mjs");
  assert.deepEqual(today, { files: built.files, plan: built.plan }, "the built page is not the one of these records: npm run build --prefix web/site");
  assert.deepEqual(await read(work), today);
  // A new revision of a publisher is followed, and the largest buffer of the card.
  let back = await change(script, revision, "0".repeat(revision.length));
  assert.match((await read(work)).files["2b"].address, /\/resolve\/0{40}\//);
  await back();
  back = await change(plan, "binding=127139840", "binding=127139841");
  const after = await read(work);
  assert.equal(after.files["2b"].binding, 127139841);
  after.files["2b"].binding = today.files["2b"].binding;
  assert.deepEqual(after, today, "and nothing else moves");
  await back();
  // Records that part are refused: a context that changes alone, a plan whose whole context is
  // not its tokens, a size that is not the pinned one, a token whose cost is not the same.
  for (const [name, from, to, says] of [
    [keys, "context_length\tUINT32\t262144", "context_length\tUINT32\t131072", /gpu_plan\.tsv/],
    [plan, "whole=6979610692", "whole=6979610693", /2b/],
    [script, "429183456", "429183457", /2b/],
    [memory, "attention_cache=25165824", "attention_cache=25165825", /2b/],
  ]) {
    back = await change(name, from, to);
    await assert.rejects(read(work), says, name);
    await back();
  }
  // A record that is worded otherwise is named, rather than read as nothing.
  await change(card, "| Total |", "| Sum |");
  await assert.rejects(read(work), /WEBGPU_GENERATION\.md/);
});

// The page online is built again when one of the files named by its workflows changes.
test("W106 · a record that changes alone builds the page again", async () => {
  const read = [...(await text("web/site/records.mjs")).matchAll(/["`]((?:fixtures|docs|scripts)\/[\w./-]+)/g)].map(([, path]) => path);
  assert.deepEqual([...new Set(read.map((path) => path.split("/")[0]))].sort(), ["docs", "fixtures", "scripts"]);
  for (const [name, event] of [["site", "push"], ["site", "pull_request"], ["pages", "push"]]) {
    const [, list] = (await text(`.github/workflows/${name}.yml`)).match(new RegExp(`^  ${event}:\n(?:    .+\n)*?    paths:\n((?:      - .+\n)+)`, "m"));
    const paths = list.trim().split("\n").map((line) => line.replace(/^ *- /, ""));
    const starts = (file) => paths.some((path) => (path.endsWith("/**") ? file.startsWith(path.slice(0, -2)) : file === path));
    assert.deepEqual(read.filter((file) => !starts(file)), [], `${name}.yml, ${event}`);
  }
});

test("W106 · the page types none of these figures", async () => {
  const { files, plan } = await load("files.mjs");
  const { NOW } = await load("chat/engine.mjs");
  const folder = join(root, "web/site");
  const names = (await readdir(folder, { recursive: true })).filter((name) => /\.(mjs|html)$/.test(name) && !name.startsWith("node_modules"));
  const values = [plan, ...Object.values(files).flatMap(Object.values)].filter((value) => typeof value === "number" && value);
  const asked = [];
  for (const name of names) {
    const code = await readFile(join(folder, name), "utf8");
    assert.deepEqual(code.match(/\d[\d.,]*(?: |&nbsp;)?(?:[KMG]i?B|tokens|slots)\b/g) ?? [], [], name);
    for (const value of values)
      for (const form of [String(value), english(value), english(value).replaceAll(",", "_")]) assert.ok(!code.includes(form), `${name} types ${form}`);
    // A product is a figure too: it is how the page used to write the cache of a token.
    for (const [product] of code.matchAll(/\b\d+(?: \* \d+)+\b/g))
      assert.ok(!values.includes(product.split(" * ").reduce((all, factor) => all * factor, 1)), `${name} types ${product}`);
    for (const [hit] of code.matchAll(/\bcontext: \d+/g)) asked.push(`${name}, ${hit}`);
    assert.doesNotMatch(code, /resolve\/[0-9a-f]{40}/, `${name} types a pinned address`);
  }
  // The context that the chat asks for is a setting of the page, written at one place.
  assert.deepEqual(asked, [`chat/engine.mjs, context: ${NOW.context}`]);
});

test("W106 · the sentences say what the chat holds beside what the files allow", async () => {
  const { said } = await load("pictures/claims.mjs");
  const { NOW } = await load("chat/engine.mjs");
  const { files } = await load("files.mjs");
  const [source, built] = await Promise.all([text("web/site/index.html"), readFile(`${site}/index.html`, "utf8")]);
  const places = (html) => [...html.matchAll(/<span data-figure="(\w+)">([^<]*)<\/span>/g)].map(([, name, figure]) => [name, figure]);
  const names = places(source).map(([name]) => name);
  // Nobody fills a place by hand. The build does, so a sentence is whole before any script runs.
  assert.equal(names.length, source.match(/data-figure/g).length);
  assert.deepEqual([...new Set(names)].sort(), Object.keys(said).sort());
  assert.deepEqual(places(source), names.map((name) => [name, ""]));
  assert.deepEqual(places(built), names.map((name) => [name, said[name]]));
  const [first, ...others] = Object.values(files).map(({ context }) => context);
  assert.equal(new Set(others).size, 1, "one sentence speaks for the other files");
  assert.deepEqual(said, { fixed: "232 MiB", slot: "224 KiB", cache: "112 MiB", held: english(NOW.context),
    allowed: english(first), others: english(others[0]) });
  // As a visitor reads them.
  const read = [...built.matchAll(/<p[ >][\s\S]*?<\/p>/g)].map(([part]) => part.replace(/<[^>]+>/g, ""));
  for (const sentence of [
    "On WebGPU, 232 MiB of tables, gains and state, then 224 KiB of F32 KV cache for each token of context: 112 MiB for the 512 that this chat holds for now.",
    "The file of Bonsai 1.7B allows 32,768 tokens, the others 262,144. This chat holds 512 for now."])
    assert.ok(read.some((part) => part.includes(sentence)), sentence);
});
