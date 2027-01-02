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
  // Every file has its engine. The 27B is closed on a phone, whatever its card. Auto takes the
  // one that opens everywhere.
  assert.deepEqual(models.filter(({ engine }) => !engine), []);
  assert.deepEqual(models.filter(({ computer }) => computer).map(({ id }) => id), ["27b"]);
  assert.deepEqual(fit(models.at(-1), card), { fits: "unknown", why: "opens if the card has 6.9 GiB free" });
  for (const device of [{ ...card, mobile: true }, { ...card, mobile: true, gpu: null }])
    assert.deepEqual(fit(models.at(-1), device), { fits: "no", why: "on a computer with a graphics card only" });
  assert.equal(fit(models.at(-1), { ...card, gpu: null }).fits, "no");
  for (const device of [card, { ...card, gpu: null }, { ...card, mobile: true }])
    assert.equal(fit(models[0], device).fits, "yes");
  const auto = pick();
  assert.equal(auto.model.bytes, here);
  assert.equal(auto.why, "opens on every device");
});

// A computer whose card has room in a buffer for the largest table of each file.
const card = { gpu: { software: false, binding: 2 ** 31 }, suspends: true, mobile: false };
const hybrids = ["2b", "4b", "9b"];

test("W116 · a hybrid is offered where a card can take it, and says why where none can", async () => {
  const { fit, models } = await load("models.mjs");
  const all = models.filter(({ id }) => hybrids.includes(id));
  const say = (device) => all.map((model) => fit(model, { ...card, ...device }));
  // No browser tells the free memory of a card: the page says what the file takes, and lets try.
  assert.deepEqual(say({}), ["514 MiB", "1.1 GiB", "2.3 GiB"]
    .map((room) => ({ fits: "unknown", why: `opens if the card has ${room} free` })));
  for (const [device, why] of [[{ gpu: null }, /WebGPU/], [{ gpu: { software: true, binding: 2 ** 31 } }, /emulated/], [{ suspends: false }, /JSPI/]])
    for (const one of say(device)) {
      assert.equal(one.fits, "no");
      assert.match(one.why, why);
    }
  // A byte short of the largest buffer closes a model, and that one alone.
  for (const [at, model] of all.entries()) {
    const closed = (binding) => say({ gpu: { software: false, binding } }).map(({ fits }) => fits === "no");
    assert.deepEqual(closed(model.binding), all.map((_, other) => other > at), model.name);
    assert.deepEqual(closed(model.binding - 1), all.map((_, other) => other >= at), model.name);
  }
  assert.equal(say({ gpu: { software: false, binding: 2 ** 27 } })[1].why, "needs a 152 MiB buffer, this GPU allows 128 MiB");
});

test("W141 · a phone opens what its limits allow, and says that nobody checked it there", async () => {
  const { fit, models } = await load("models.mjs");
  const all = models.filter(({ id }) => hybrids.includes(id));
  const phone = { ...card, mobile: true };
  assert.deepEqual(all.map((model) => fit(model, phone)), ["514 MiB", "1.1 GiB", "2.3 GiB"]
    .map((room) => ({ fits: "unknown", why: `not checked on a phone yet, opens if it has ${room} free` })));
  // What closes a model on a computer closes it there, for the same reason.
  for (const model of all)
    for (const less of [{ gpu: null }, { gpu: { software: true, binding: 2 ** 31 } }, { suspends: false }, { gpu: { software: false, binding: model.binding - 1 } }]) {
      assert.equal(fit(model, { ...phone, ...less }).fits, "no", model.name);
      assert.deepEqual(fit(model, { ...phone, ...less }), fit(model, { ...card, ...less }));
    }
  // Its card, as that of an ARM machine, shares a row of a table of the 1.7B between four lanes. A
  // hybrid, and every other card, keep the count of the plan.
  const { arm } = await load("machine.mjs");
  const { Engine, PLAN } = await load("chat/engine.mjs");
  const dense = models.find(({ id }) => !hybrids.includes(id));
  const lanes = async (found, model = dense) => {
    let asked;
    const start = async (_file, { settings }) => ((asked = settings), { backend: "webgpu", dispose() {} });
    await new Engine(new Blob(["model"]), model, { path: "webgpu", arm: arm(found) }, start).open();
    return asked.lanes;
  };
  const of = (vendor) => ({ ...card, gpu: { ...card.gpu, vendor } });
  for (const found of [phone, of("qualcomm"), of("arm"), of("apple")]) {
    assert.equal(await lanes(found), 4);
    for (const model of all) assert.equal(await lanes(found, model), PLAN.lanes, model.name);
  }
  for (const found of [card, of("nvidia"), of("intel"), null]) assert.equal(await lanes(found), PLAN.lanes);
});

// A second reading of the records, that shares no code with the build and takes other lines
// wherever they exist: the dimensions of a file rather than the plan made from them.
const F32 = 4;
// In pages of 4 bits, 128 tokens share a mean in 16 bits for each value, and a row of a head has a
// scale of 16 bits.
const H4 = { bits: 4, tokens: 128, half: 2 };
// A card takes the signs of a ternary table apart: 32 bytes for each block of 128 values.
const SIGNS = { weights: 128, bytes: 32 };
async function recorded(id) {
  const first = id === "1.7b";
  const keys = Object.fromEntries([...(await text(first ? "fixtures/bonsai-1.7b/configuration.tsv" : `fixtures/hybrid/configuration_${id}.tsv`))
    .matchAll(/^key\tqwen\d+\.([\w.]+)\tUINT32\t(\d+)$/gm)].map(([, key, value]) => [key, Number(value)]));
  // One block in so many keeps a cache. The others keep a state that does not grow.
  const cached = keys.block_count / (keys.full_attention_interval ?? 1);
  // The plan of the card at the context of the file, read as one line of text: in floats for the
  // 1.7B, in pages of 4 bits for the others.
  const at = first ? `context\t${id}\t${keys.context_length}` : `pages\t${id}\th4`;
  const [, fixed, all] = (await text("fixtures/hybrid/gpu_plan.tsv")).match(new RegExp(`^${at}\t.*\tfixed=(\\d+)\twhole=(\\d+)$`, "m"));
  const head = keys["attention.key_length"];
  const row = first ? head * F32 : (head * H4.bits) / 8 + H4.half + (head * H4.half) / H4.tokens;
  const common = { context: keys.context_length, fixed: Number(fixed), whole: Number(all), think: !first,
    kv: first ? "f32" : "h4", slot: cached * 2 * keys["attention.head_count_kv"] * row };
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

// The figures of a card come from the record of its plan. It was written with the steps and the
// lanes that the page asks, and the test of the plan of the engine, in Rust, holds to it. The
// binaries that the page serves are asked which files they take.
test("W106 · the plan shown is the one of the engine, and its files are those of the page", async () => {
  const { files } = await load("files.mjs");
  const { PLAN } = await load("chat/engine.mjs");
  const record = await text("fixtures/hybrid/gpu_plan.tsv");
  assert.match(record, new RegExp(`^settings\t.*\tsteps=${PLAN.steps}\tlanes=${PLAN.lanes}\t`, "m"));
  const [, held] = record.match(/^context\t1\.7b\t512\t.*\twhole=(\d+)$/m);
  const engine = await text("crates/tacosgpu-web/tests/resident.rs");
  assert.equal(whole(engine.match(/const WHOLE: u64 = ([\d_]+);/)[1]), Number(held));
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
  const [keys, memory, plan] = ["fixtures/hybrid/configuration_2b.tsv", "fixtures/hybrid/memory.tsv", "fixtures/hybrid/gpu_plan.tsv"];
  const [script, revision] = ["scripts/fetch_hybrid_model.sh", "a6032a5089ac27e96be3a80c7b42d1ad0bd89887"];
  for (const name of ["fixtures/bonsai-1.7b", "fixtures/hybrid", "scripts/fetch_pinned_model.sh", script])
    await cp(join(root, name), join(work, name), { recursive: true });
  const change = async (name, from, to) => {
    const before = await text(name);
    assert.ok(before.includes(from), `${name}: ${from}`);
    await writeFile(join(work, name), before.replace(from, to));
    return () => writeFile(join(work, name), before);
  };
  const today = await read(root);
  const { files } = await load("files.mjs");
  assert.deepEqual(today, { files }, "the built page is not the one of these records: npm run build --prefix web/site");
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
    [plan, "whole=1381910596", "whole=1381910597", /2b/],
    [script, "429183456", "429183457", /2b/],
    [memory, "attention_cache=25165824", "attention_cache=25165825", /2b/],
  ]) {
    back = await change(name, from, to);
    await assert.rejects(read(work), says, name);
    await back();
  }
  // A record that is worded otherwise is named, rather than read as nothing.
  await change(plan, "limits\t1.7b", "limit\t1.7b");
  await assert.rejects(read(work), /gpu_plan\.tsv/);
});

// The page online is built again when one of the files named by its workflows changes.
test("W106 · a record that changes alone builds the page again", async () => {
  const read = [...(await text("web/site/records.mjs")).matchAll(/["`]((?:fixtures|docs|scripts)\/[\w./-]+)/g)].map(([, path]) => path);
  assert.deepEqual([...new Set(read.map((path) => path.split("/")[0]))].sort(), ["fixtures", "scripts"]);
  for (const [name, event] of [["site", "push"], ["site", "pull_request"], ["pages", "push"]]) {
    const [, list] = (await text(`.github/workflows/${name}.yml`)).match(new RegExp(`^  ${event}:\n(?:    .+\n)*?    paths:\n((?:      - .+\n)+)`, "m"));
    const paths = list.trim().split("\n").map((line) => line.replace(/^ *- /, ""));
    const starts = (file) => paths.some((path) => (path.endsWith("/**") ? file.startsWith(path.slice(0, -2)) : file === path));
    assert.deepEqual(read.filter((file) => !starts(file)), [], `${name}.yml, ${event}`);
  }
});

test("W106 · the page types none of these figures", async () => {
  const { files } = await load("files.mjs");
  const folder = join(root, "web/site");
  const names = (await readdir(folder, { recursive: true })).filter((name) => /\.(mjs|html)$/.test(name) && !name.startsWith("node_modules"));
  const values = Object.values(files).flatMap(Object.values).filter((value) => typeof value === "number" && value);
  for (const name of names) {
    const code = await readFile(join(folder, name), "utf8");
    assert.deepEqual(code.match(/\d[\d.,]*(?: |&nbsp;)?(?:[KMG]i?B|tokens|slots)\b/g) ?? [], [], name);
    // A whole number: the 8576 bytes of a token are not in 1048576.
    for (const value of values)
      for (const form of [String(value), english(value), english(value).replaceAll(",", "_")])
        assert.doesNotMatch(code, new RegExp(`(?<![\\d_,])${form}(?![\\d_])`), `${name} types ${form}`);
    // A product is a figure too: it is how the page used to write the cache of a token.
    for (const [product] of code.matchAll(/\b\d+(?: \* \d+)+\b/g))
      assert.ok(!values.includes(product.split(" * ").reduce((all, factor) => all * factor, 1)), `${name} types ${product}`);
    assert.doesNotMatch(code, /\bcontext: \d+/, `${name} asks for a context of its own`);
    assert.doesNotMatch(code, /resolve\/[0-9a-f]{40}/, `${name} types a pinned address`);
  }
});

test("W106 · the sentences say what each file allows, and what a card takes for it", async () => {
  const { said } = await load("pictures/claims.mjs");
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
  assert.deepEqual(said, { fixed: "250 MiB", slot: "224 KiB", cache: "7.0 GiB", allowed: english(first), others: english(others[0]) });
  // As a visitor reads them.
  const read = [...built.matchAll(/<p[ >][\s\S]*?<\/p>/g)].map(([part]) => part.replace(/<[^>]+>/g, ""));
  for (const sentence of [
    "On WebGPU, Bonsai 1.7B takes 250 MiB of tables, gains and state before its first token, then 224 KiB of F32 KV cache for each token read or written: 7.0 GiB for the 32,768 tokens of its file.",
    "Without them, Bonsai 1.7B still runs: the worker opens WASM SIMD, then scalar WASM, and returns a typed reason. The larger models need a graphics card.",
    "A model that opens on a card has the context of its file: 32,768 tokens for Bonsai 1.7B, 262,144 for the others."])
    assert.ok(read.some((part) => part.includes(sentence)), sentence);
});
