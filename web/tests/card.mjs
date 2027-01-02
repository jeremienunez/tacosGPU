// What a graphics card changes for the page, without a card nor a model: who finds it, what the
// worker tells the engine, when the processor stands in, and how a request is stopped. Run by
// module.mjs, on the same build. What the engine asks of a card is held by the Rust tests, and
// what a real one answers by web/gpu/tests.
import assert from "node:assert/strict";
import { copyFile, mkdir, mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { answering, AUTO, CARD, dir, engine, jspi, loadBonsai, noWorker, refusal, SizedBlob, withCard,
  worker } from "./stand-in.mjs";

const { find, CardFailure } = await import(pathToFileURL(dir + "/gpu/find-card.mjs"));
const { BrowserCard } = await import(pathToFileURL(dir + "/gpu/card.mjs"));
const small = () => new Blob([new Uint8Array(17)]);
const asked = { type: "generate", kind: "text", input: Uint8Array.of(97), limit: 1 };
// A card that the worker hands to its module, as the browser gives it.
const given = { imports: () => ({ said: "the card" }) };

test("the settings of a card go to the engine as they are given, and no value is added", async t => {
  jspi(t);
  const file = small();
  const { seen, exports } = engine(file, { declared: 1024 });
  const { posted, fetched, send } = await worker(t, exports, await withCard(t, () => given));
  await send({ type: "load", file, ...CARD, settings: { ...CARD.settings, timed: false, "gpu-budget-bytes": 2 ** 33 } });
  assert.deepEqual(posted.splice(0), [{ type: "ready", backend: "webgpu", context: 1024, room: 3072, thinks: false }]);
  assert.deepEqual(fetched, ["webgpu.wasm"]);
  assert.equal(seen.lines[0], "activation=int8\nactivation-group=32\nkv-format=f32\nkv-home=card\n" +
    "placement=card\nsteps=8\nlanes=16\ntimed=off\ngpu-budget-bytes=8589934592\n");
  await send(asked);
  assert.deepEqual(posted.map(message => message.type), ["done"]);
});

test("without a card the processor stands in for a file that it serves, and says why", async t => {
  for (const why of ["NoJSPI", "SoftwareCard", "BackendUnavailable"]) {
    const file = small();
    const { seen, exports } = engine(file);
    const none = CardFailure => { throw new CardFailure(why); };
    const { posted, fetched, send } = await worker(t, exports, await withCard(t, none));
    await send({ type: "load", file, ...CARD, context: 1024 });
    assert.deepEqual(posted, [{ type: "ready", backend: "scalar", fallback: why, context: 1024, room: 3072, thinks: false }]);
    // The plan of a card is not told to it: only the format of the keys and values, which it reads too.
    assert.deepEqual([fetched, seen.lines], [["scalar.wasm"], ["kv-format=f32\ncontext=1024\n"]]);
  }
});

test("asked for itself, the processor hears each setting as it is given", async t => {
  // What it does not read is refused there by its name: nothing is dropped on the way.
  for (const [settings, lines] of [[{ "kv-format": "f16" }, "kv-format=f16\n"], [undefined, ""],
    [{ "kv-format": "f32", lanes: 16 }, "kv-format=f32\nlanes=16\n"]]) {
    const file = small();
    const { seen, exports } = engine(file);
    const { send } = await worker(t, exports);
    await send({ type: "load", file, backend: "auto", settings, context: 1024 });
    assert.deepEqual(seen.lines, [lines + "context=1024\n"]);
  }
});

test("without a card a file that the processor does not serve is refused, and not read", async t => {
  const file = small();
  const { seen, exports } = engine(file, { takes: false });
  const none = CardFailure => { throw new CardFailure("SoftwareCard"); };
  const { posted, send } = await worker(t, exports, await withCard(t, none));
  await send({ type: "load", file, ...CARD });
  assert.deepEqual(posted.splice(0), [{ type: "error", code: "SoftwareCard", setting: "backend" }]);
  assert.deepEqual([seen.lines, seen.contexts], [[], []]);
  await send(asked);
  assert.deepEqual(posted, [{ type: "error", code: "Busy" }]);
});

test("what the engine refuses on a card is refused with its figures: nothing stands in", async t => {
  jspi(t);
  for (const [word, code, setting] of [[4, "InsufficientMemory", "gpu-budget-bytes"],
    [6, "InvalidContext", "context"], [3, "DeviceLimits", "context"], [2, "DeviceLost", undefined]]) {
    const file = small();
    const says = `${code}: 360846312 bytes, and 360846311 are given`;
    const { exports } = engine(file, { refused: { word, code, setting, says } });
    const { posted, fetched, send } = await worker(t, exports, await withCard(t, () => given));
    await send({ type: "load", file, ...CARD, context: 1024 });
    assert.deepEqual(posted, [{ type: "error", code, ...(setting && { setting }), says }]);
    assert.deepEqual(fetched, ["webgpu.wasm"]);
  }
});

// Found by the short trial of the bench on a real device: the worker asked the module for a value
// at each request, while the device held the module suspended, and every generation failed.
test("while the engine waits for the card, no export is entered, and the page can stop it", async t => {
  jspi(t);
  const file = small();
  const { exports } = engine(file);
  let waiting = false;
  let answer;
  for (const [name, call] of Object.entries(exports)) {
    if (typeof call !== "function") continue;
    exports[name] = (...all) => (assert.equal(waiting, false, name + " was entered"), call(...all));
  }
  exports.generate = async () => {
    waiting = true;
    await new Promise(done => { answer = done; });
    waiting = false;
    return exports.page.cancelled() ? 1 : 0;
  };
  const { posted, send } = await worker(t, exports, await withCard(t, () => given));
  await send({ type: "load", file, ...CARD });
  posted.length = 0;
  for (const stopped of [true, false]) {
    const ended = send(asked);
    await new Promise(setImmediate);
    await send(asked);
    assert.deepEqual(posted.splice(0), [{ type: "error", code: "Busy" }]);
    if (stopped) await send({ type: "cancel" });
    answer();
    await ended;
    assert.equal(posted.splice(0)[0].stop, stopped ? "eos" : "limit");
  }
});

test("a request that is stopped leaves the model of a card open, and ends the one of the processor", async t => {
  for (const [backend, more] of [["webgpu", CARD], ["simd", AUTO]]) {
    // A worker whose engine stops when it hears that the page wants no more.
    const sent = [];
    let ended = false;
    const replies = { load: { type: "ready", backend, context: 8, room: 8, thinks: false }, cancel: { type: "error", code: "Cancelled" } };
    globalThis.Worker = class {
      postMessage(message) {
        sent.push(message.type);
        const data = replies[message.type];
        if (data) queueMicrotask(() => this.onmessage({ data }));
      }
      terminate() { ended = true; }
    };
    t.after(() => { delete globalThis.Worker; });
    const model = await loadBonsai(new SizedBlob(), more);
    const ending = new AbortController();
    const made = model.generate("a", { signal: ending.signal });
    await new Promise(setImmediate);
    ending.abort();
    await assert.rejects(made, refusal("Cancelled"));
    const card = backend === "webgpu";
    assert.deepEqual([model.closed, ended, sent.at(-1)], [!card, !card, card ? "cancel" : "generate"]);
  }
});

test("each answer, and each refusal of a request, brings what held for it", async t => {
  const file = small();
  const said = { settings: [{ name: "context", origin: "file", value: "1024" }], blocks: ["processor"] };
  const ends = [0, 3, 0];
  const { exports } = engine(file, { status: () => {
    const word = ends.shift();
    const told = new TextEncoder().encode(JSON.stringify({ ...said, stop: "limit" }));
    new Uint8Array(exports.memory.buffer).set(told);
    if (ends.length) exports.page.ended(0, told.length);
    return word;
  } });
  const { posted, send } = await worker(t, exports);
  await send({ type: "load", file, ...AUTO });
  posted.length = 0;
  for (let count = 0; count < 3; count++) await send(asked);
  // On a processor the worker adds the memory of the module.
  const held = { ...said, memory: exports.memory.buffer.byteLength };
  // Nothing is left of the request before when the engine says nothing.
  assert.deepEqual(posted.map(({ type, account }) => [type, account]),
    [["done", held], ["error", held], ["done", undefined]]);
  const page = answering(t, { room: 8 }, { stop: "eos", account: held });
  const model = await loadBonsai(new SizedBlob(), AUTO);
  assert.deepEqual((await model.generate("a")).account, held);
  assert.equal(page.length, 2);
});

// What follows was found by the inspection of the executor: each of these faults went unseen.
test("a card that fails to be found, and a module that is missing, are no reason to stand in", async t => {
  jspi(t);
  for (const broken of ["find", "webgpu.wasm"]) {
    const file = small();
    const { seen, exports } = engine(file);
    const find = () => { if (broken === "find") throw new Error("a fault of the page"); return given; };
    const { posted, fetched, send } = await worker(t, exports, await withCard(t, find));
    if (broken !== "find") t.mock.method(globalThis, "fetch", async url => {
      fetched.push(url.pathname.split("/").at(-1));
      return new Response(null, { status: 404 });
    });
    await send({ type: "load", file, ...CARD });
    assert.deepEqual(posted, [{ type: "error", code: "BackendUnavailable" }], broken);
    assert.deepEqual([fetched, seen.contexts], [broken === "find" ? [] : ["webgpu.wasm"], []]);
  }
});

test("a worker whose engine broke answers nothing more, and a refusal keeps no reason of another", async t => {
  const file = small();
  const told = new TextEncoder().encode(JSON.stringify({ code: "InvalidPrompt", says: "too long" }));
  const REFUSED = 3;
  const ends = [() => (exports.page.refused(0, told.length), REFUSED), () => REFUSED,
    () => { throw Error("broken"); }];
  const { exports } = engine(file, { status: () => {
    new Uint8Array(exports.memory.buffer).set(told);
    return ends.shift()();
  } });
  const { posted, send } = await worker(t, exports);
  await send({ type: "load", file, ...AUTO });
  posted.length = 0;
  for (let count = 0; count < 4; count++) await send(asked);
  assert.deepEqual(posted, [{ type: "error", code: "InvalidPrompt", says: "too long" },
    { type: "error", code: "GenerationFailed" }, { type: "error", code: "GenerationFailed" },
    { type: "error", code: "Busy" }]);
});

// A page whose worker says nothing by itself: the test answers for it.
function silent(t) {
  const made = { sent: [], ended: false };
  globalThis.Worker = class {
    constructor() { made.says = data => this.onmessage({ data }); }
    postMessage(message) { made.sent.push(message.type); }
    terminate() { made.ended = true; }
  };
  t.after(() => { delete globalThis.Worker; });
  return made;
}

test("nothing of a request that was given up reaches the page, not even its answer", async t => {
  const page = silent(t);
  const opening = loadBonsai(new SizedBlob(), CARD);
  page.says({ type: "ready", backend: "webgpu", context: 8, room: 8, thinks: false });
  const model = await opening;
  const account = { settings: [], blocks: ["card"] };
  const ends = [{ type: "error", code: "Cancelled", account }, { type: "done", stop: "limit", tail: "", part: "answer", account }];
  for (const end of ends) {
    const giving = new AbortController();
    const seen = [];
    const made = model.generate("a", { signal: giving.signal, onPrefill: count => seen.push(count),
      onToken: ({ id }) => { seen.push(id); giving.abort(); } });
    page.says({ type: "prefill", tokens: 1 });
    // The card had chosen these four at once.
    for (const id of [5, 6, 7, 8]) page.says({ type: "token", id, text: "b", part: "answer" });
    page.says(end);
    await assert.rejects(made, e => refusal("Cancelled")(e) && (assert.deepEqual(e.account, account), true));
    assert.deepEqual([seen, model.closed, page.ended], [[1, 5], false, false]);
  }
  // The next one has its whole answer. A signal that comes after it stops no other request.
  const late = new AbortController();
  const seen = [];
  const made = model.generate("a", { signal: late.signal, onToken: ({ text }) => seen.push(text) });
  page.says({ type: "token", id: 5, text: "b", part: "answer" });
  page.says({ type: "token", id: 6, text: "", part: "answer" });
  page.says({ type: "done", stop: "eos", tail: "c", part: "answer" });
  assert.deepEqual({ ...await made, seen },
    { text: "bc", thinking: "", tokens: 2, stop: "eos", account: undefined, seen: ["b", ""] });
  page.sent.length = 0;
  const other = model.generate("a");
  late.abort();
  page.says({ type: "done", stop: "eos", tail: "d", part: "answer" });
  assert.equal((await other).text, "d");
  assert.deepEqual(page.sent, ["generate"]);
});

test("a page that gives up while the model opens ends its worker, and hears of a card that it lacks", async t => {
  const page = silent(t);
  const giving = new AbortController();
  const opening = loadBonsai(new SizedBlob(), { ...CARD, signal: giving.signal });
  giving.abort();
  await assert.rejects(opening, refusal("Cancelled"));
  assert.deepEqual([page.ended, page.sent], [true, ["load"]]);
  answering(t, { fallback: "NoJSPI" });
  assert.equal((await loadBonsai(new SizedBlob(), CARD)).fallback, "NoJSPI");
});

test("a context among the settings is refused by its name, not lost in silence", async t => {
  noWorker(t);
  for (const more of [AUTO, CARD])
    await assert.rejects(loadBonsai(new SizedBlob(), { ...more, settings: { ...more.settings, context: 512 } }),
      refusal("InvalidSetting", "context"));
});

// A browser whose demands for a card are answered one after the other.
const browser = (...answers) => {
  const demands = [];
  return { demands, requestAdapter: async asked => (demands.push(asked), answers.shift()) };
};

test("a card is asked for twice, and one that the processor imitates is none", async t => {
  await assert.rejects(find(browser({})), e => e instanceof CardFailure && e.message === "NoJSPI");
  jspi(t);
  const late = browser(null, {});
  assert.ok(await find(late) instanceof BrowserCard);
  assert.equal(late.demands.length, 2);
  for (const [gpu, message] of [[undefined, "BackendUnavailable"], [browser(null, null), "BackendUnavailable"],
    [browser({ info: { isFallbackAdapter: true } }), "SoftwareCard"], [browser({ isFallbackAdapter: true }), "SoftwareCard"]]) {
    await assert.rejects(find(gpu), e => e instanceof CardFailure && e.message === message);
  }
});

// The kernels of a batch need a function of the shader language, which the card does not have
// among its own: the browser lists it apart.
test("the module hears what the shader language of the browser has, and no from one without a list", async t => {
  jspi(t);
  const name = "packed_4x8_integer_dot_product";
  const memory = new Uint8Array(64);
  const size = new TextEncoder().encodeInto(name, memory).written;
  const told = card => card.imports(() => memory.buffer).speaks(0, size);
  for (const [language, heard] of [[new Set([name]), true], [new Set(["pointer_composite_access"]), false],
    [new Set(), false], [undefined, false]]) {
    assert.equal(told(new BrowserCard({}, language)), heard, String(language && [...language]));
    // The one that is found has the list of its browser.
    assert.equal(told(await find({ requestAdapter: async () => ({}), wgslLanguageFeatures: language })), heard);
  }
});

// card-page.mjs is the page of the proofs of the card, which Chrome runs. It surrounds the card of
// the browser: what it leaves out on the way, a proof is refused for.
test("the page of the proofs gives each of its cards the shader language of the browser", async t => {
  jspi(t);
  const stage = await mkdtemp(join(tmpdir(), "tacosgpu-proofs-"));
  t.after(() => rm(stage, { recursive: true }));
  await mkdir(join(stage, "gpu"));
  await copyFile(new URL("card-page.mjs", import.meta.url), join(stage, "card-page.mjs"));
  for (const file of ["card.mjs", "find-card.mjs", "card-buffers.mjs"])
    await copyFile(join(dir, "gpu", file), join(stage, "gpu", file));
  const name = "packed_4x8_integer_dot_product";
  const memory = new Uint8Array(64);
  const size = new TextEncoder().encodeInto(name, memory).written;
  // A browser whose language has the name, and what else the page asks of its surroundings.
  const gpu = { wgslLanguageFeatures: new Set([name]), requestAdapter: async () => ({ requestDevice() {} }) };
  const navigator = Object.getOwnPropertyDescriptor(globalThis, "navigator");
  Object.defineProperty(globalThis, "navigator", { value: { gpu }, configurable: true });
  Object.assign(globalThis, { GPUBufferUsage: { MAP_READ: 1, COPY_DST: 8 }, addEventListener() {}, removeEventListener() {} });
  t.after(() => {
    Object.defineProperty(globalThis, "navigator", navigator);
    for (const given of ["GPUBufferUsage", "addEventListener", "removeEventListener"]) delete globalThis[given];
  });
  // Its module has one proof: it takes a card and asks it what its language has.
  const heard = [];
  t.mock.method(globalThis, "fetch", async () => new Response());
  t.mock.method(WebAssembly, "compileStreaming", async () => ({}));
  t.mock.method(WebAssembly, "instantiate", async (_, { card, page }) => ({ exports: { memory,
    prove: async () => {
      await page.another();
      heard.push(card.speaks(0, size));
    } } }));
  const { prove } = await import(pathToFileURL(join(stage, "card-page.mjs")));
  // The card of the product, then the one that the processor imitates.
  for (const software of [0, 1]) assert.deepEqual((await prove(0, software)).lines, []);
  assert.deepEqual(heard, [true, true]);
});

// A card that the page closes while its module waits for it. Found by the review of the executor:
// it was left open, or the module fell on a card that was no longer there.
const LOST = 1;
function closing() {
  let lose;
  const device = { destroyed: 0, lost: new Promise(done => { lose = done; }), pushErrorScope() {},
    popErrorScope: async () => null, destroy() { this.destroyed++; lose({ reason: "destroyed" }); },
    queue: { onSubmittedWorkDone: async () => {} }, createBuffer: () => ({ destroy() {} }) };
  return device;
}

test("a card closed while the browser opens it, or while it gives its buffers, is given back", async t => {
  jspi(t);
  globalThis.GPUBufferUsage = { MAP_READ: 1, COPY_DST: 8, COPY_SRC: 4, STORAGE: 128 };
  t.after(() => { delete globalThis.GPUBufferUsage; });
  const memory = new Uint8Array(256);
  const told = demand => (memory.set(new TextEncoder().encode(demand)), demand.length);
  const open = '{"limits":{},"features":[]}', take = "[[16,false],[16,true]]";

  const first = closing();
  let give;
  const card = new BrowserCard({ requestDevice: () => new Promise(done => { give = done; }) }).imports(() => memory.buffer);
  const opening = card.open(0, told(open));
  card.close();
  give(first);
  assert.deepEqual([await opening, first.destroyed], [LOST, 1]);

  const second = closing();
  const other = new BrowserCard({ requestDevice: async () => second }).imports(() => memory.buffer);
  assert.equal(await other.open(0, told(open)), 0);
  const taking = other.take(0, told(take));
  other.close();
  assert.deepEqual([await taking, second.destroyed], [LOST, 1]);
});

// The keys and values follow a text: larger buffers take the place of others while it goes on.
test("a buffer that is given back leaves its number to nobody, and a list that is forgotten is not run", async t => {
  jspi(t);
  globalThis.GPUBufferUsage = { MAP_READ: 1, COPY_DST: 8, COPY_SRC: 4, STORAGE: 128 };
  t.after(() => { delete globalThis.GPUBufferUsage; });
  const memory = new Uint8Array(256);
  const told = demand => (memory.set(new TextEncoder().encode(demand)), demand.length);
  const done = [];
  let full = false;
  const pass = { setPipeline() {}, setBindGroup() {}, dispatchWorkgroups: (...groups) => done.push(["run", ...groups]), end() {} };
  const device = { ...closing(), made: 0,
    popErrorScope: async () => (full ? { message: "no room" } : null),
    createBuffer({ size }) {
      const name = "buffer " + this.made++;
      return { name, size, destroy: () => done.push(["destroy", name]) };
    },
    createCommandEncoder: () => ({ beginComputePass: () => pass, finish: () => "commands",
      copyBufferToBuffer: (from, at, into, start, size) => done.push(["copy", from.name, at, into.name, start, size]) }),
    createShaderModule: () => ({}), createBindGroupLayout: () => ({}), createPipelineLayout: () => ({}),
    createComputePipelineAsync: async () => ({}), createBindGroup: ({ entries }) => entries,
  };
  device.queue.submit = commands => done.push(["submit", ...commands]);
  const card = new BrowserCard({ requestDevice: async () => device }).imports(() => memory.buffer);
  await card.open(0, told('{"limits":{},"features":[]}'));
  assert.equal(await card.take(0, told("[[16,false],[16,false]]")), 0);
  // Without room nothing is taken: the next ones have the numbers that these would have had.
  const NO_ROOM = 3;
  full = true;
  assert.equal(await card.take(0, told("[[64,false],[64,false]]")), NO_ROOM);
  full = false;
  assert.deepEqual(done.splice(0), [["destroy", "buffer 2"]]);
  assert.equal(await card.take(0, told("[[32,false]]")), 0);
  card.copy(0, 2, 16n);
  card.give_back(0);
  assert.deepEqual(done.splice(0),
    [["copy", "buffer 0", 0, "buffer 3", 0, 16], ["submit", "commands"], ["destroy", "buffer 0"]]);
  assert.equal(await card.take(0, told("[[48,false]]")), 0);
  card.copy(1, 3, 8n);
  assert.deepEqual(done.splice(0), [["copy", "buffer 1", 0, "buffer 4", 0, 8], ["submit", "commands"]]);

  globalThis.GPUShaderStage = { COMPUTE: 4 };
  t.after(() => { delete globalThis.GPUShaderStage; });
  await card.compile(0, told('{"texts":["a"],"kernels":[{"name":"a","text":0,"entry":"a","constants":{},"slots":[[0,true]]}]}'));
  const list = groups => card.ready(0, told(`[[0,[${groups}],[[0,1,0,16]]]]`));
  const run = number => {
    new Uint32Array(memory.buffer, 128, 1)[0] = number;
    card.submit(128, 1, 136, 0, 0);
  };
  assert.equal(list([1, 1]), 0);
  card.forget();
  assert.equal(list([2, 1]), 1);
  run(1);
  assert.deepEqual(done.splice(0), [["run", 2, 1], ["submit", "commands"]]);
  assert.throws(() => run(0), TypeError);
});

test("a request that the card has no room for is refused, and the model stays open", async t => {
  jspi(t);
  const file = small();
  const NO_PLACE = 3;
  let ends = [NO_PLACE, 0];
  const { exports } = engine(file, { status: () => {
    const word = ends.shift();
    const told = new TextEncoder().encode(JSON.stringify({ code: "InsufficientMemory", setting: "context" }));
    new Uint8Array(exports.memory.buffer).set(told);
    if (word) exports.page.refused(0, told.length);
    return word;
  } });
  const { posted, send } = await worker(t, exports, await withCard(t, () => given));
  await send({ type: "load", file, ...CARD });
  posted.length = 0;
  await send(asked);
  await send(asked);
  const refused = { type: "error", code: "InsufficientMemory", setting: "context", open: true };
  assert.deepEqual([posted[0], posted[1].type], [refused, "done"]);
  // The page keeps its model on that mark, and ends it without.
  for (const mark of [true, false]) {
    const page = silent(t);
    const opening = loadBonsai(new SizedBlob(), CARD);
    page.says({ type: "ready", backend: "webgpu", context: 8, room: 8, thinks: false });
    const model = await opening;
    const made = model.generate("a");
    page.says({ ...refused, open: mark });
    await assert.rejects(made, refusal("InsufficientMemory", "context"));
    assert.deepEqual([model.closed, page.ended], [!mark, !mark]);
  }
});
