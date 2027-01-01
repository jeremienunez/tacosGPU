// What a graphics card changes for the page, without a card nor a model: who finds it, what the
// worker tells the engine, when the processor stands in, and how a request is stopped. Run by
// module.mjs, on the same build. What the engine asks of a card is held by the Rust tests, and
// what a real one answers by web/gpu/tests.
import assert from "node:assert/strict";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { answering, AUTO, CARD, dir, engine, jspi, loadBonsai, refusal, SizedBlob, withCard,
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
  assert.deepEqual(posted.splice(0), [{ type: "ready", backend: "webgpu", context: 1024, room: 3072 }]);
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
    assert.deepEqual(posted, [{ type: "ready", backend: "scalar", fallback: why, context: 1024, room: 3072 }]);
    // The plan of a card is not told to it.
    assert.deepEqual([fetched, seen.lines], [["scalar.wasm"], ["context=1024\n"]]);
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
    const replies = { load: { type: "ready", backend, context: 8, room: 8 }, cancel: { type: "error", code: "Cancelled" } };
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
  const held = { settings: [{ name: "context", origin: "file", value: "1024" }], blocks: ["processor"] };
  const ends = [0, 3, 0];
  const { exports } = engine(file, { status: () => {
    const word = ends.shift();
    const told = new TextEncoder().encode(JSON.stringify({ ...held, stop: "limit" }));
    new Uint8Array(exports.memory.buffer).set(told);
    if (ends.length) exports.page.ended(0, told.length);
    return word;
  } });
  const { posted, send } = await worker(t, exports);
  await send({ type: "load", file, ...AUTO });
  posted.length = 0;
  for (let count = 0; count < 3; count++) await send(asked);
  // Nothing is left of the request before when the engine says nothing.
  assert.deepEqual(posted.map(({ type, account }) => [type, account]),
    [["done", held], ["error", held], ["done", undefined]]);
  const page = answering(t, { room: 8 }, { stop: "eos", account: held });
  const model = await loadBonsai(new SizedBlob(), AUTO);
  assert.deepEqual((await model.generate("a")).account, held);
  assert.equal(page.length, 2);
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
