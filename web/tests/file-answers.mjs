// What the web module leaves to the model file, and what it asks of its caller (W113), then how
// far a generation goes and which end it says (W112), without a model. Run by module.mjs, on the
// same build. The stops of the engine itself are held by crates/tacosgpu-web/tests.
import assert from "node:assert/strict";
import { test } from "node:test";
import { answering, AUTO, engine, loadBonsai, NO_ROOM, NONE, noWorker, refusal, SizedBlob,
  worker } from "./stand-in.mjs";

const DECLARED = 1024;
const small = () => new Blob([new Uint8Array(17)]);
const asked = limit => ({ type: "generate", kind: "text", input: Uint8Array.of(97), limit });

test("a backend that is missing or unknown is refused by its name, and nothing is created", async t => {
  noWorker(t);
  const named = refusal("BackendUnavailable", "backend");
  await assert.rejects(loadBonsai(new SizedBlob()), named);
  for (const backend of [undefined, null, "", "cpu", "WebGPU", 1]) {
    await assert.rejects(loadBonsai(new SizedBlob(), { backend, context: 512 }), named);
  }
});

test("the page gives no value of its own for the context nor for the quota", async t => {
  const sent = answering(t, { context: 32768, room: 32768 });
  const model = await loadBonsai(new SizedBlob(), AUTO);
  assert.deepEqual([sent[0].context, model.context], [undefined, 32768]);
  await model.generate("a");
  await model.generate("a", {});
  await model.generate([{ role: "user", text: "a" }], { onToken() {} });
  // Any positive count is sent as it is: the engine knows what its context holds.
  for (const maxNewTokens of [1, 32767, 32768, 2 ** 40]) await model.generate("a", { maxNewTokens });
  assert.deepEqual(sent.slice(1).map(message => message.limit),
    [undefined, undefined, undefined, 1, 32767, 32768, 2 ** 40]);
  for (const maxNewTokens of [0, -1, 1.5, NaN, Infinity, "8", null]) {
    await assert.rejects(model.generate("a", { maxNewTokens }), refusal("InvalidPrompt", "maxNewTokens"));
  }
  assert.equal(sent.length, 8);
});

test("the page passes on the end that the worker says, and the setting of a refusal", async t => {
  for (const stop of ["limit", "eos", "context"]) {
    answering(t, {}, { stop });
    const model = await loadBonsai(new SizedBlob(), { ...AUTO, context: DECLARED });
    assert.equal((await model.generate("a")).stop, stop);
  }
  answering(t, { type: "error", code: "InsufficientMemory", setting: "context" });
  await assert.rejects(loadBonsai(new SizedBlob(), AUTO), refusal("InsufficientMemory", "context"));
});

test("without a context the worker takes the length that the file declares", async t => {
  const file = small();
  const { seen, exports } = engine(file, { declared: DECLARED });
  const { posted, send } = await worker(t, exports);
  await send({ type: "load", file, ...AUTO });
  assert.deepEqual(posted.splice(0),
    [{ type: "ready", backend: "scalar", context: DECLARED, room: DECLARED * 3, thinks: false }]);
  assert.deepEqual(seen.contexts, [DECLARED]);
});

test("a declared length that the memory does not hold is refused, and no smaller one is tried", async t => {
  const file = small();
  const { seen, exports } = engine(file, { refused: NO_ROOM });
  const { posted, send } = await worker(t, exports);
  await send({ type: "load", file, ...AUTO });
  assert.deepEqual(posted.splice(0), [{ type: "error", code: "InsufficientMemory", setting: "context" }]);
  assert.deepEqual(seen.contexts, [32768]);
  // The module was not created: it serves nothing.
  await send(asked(1));
  assert.deepEqual([posted, seen.quotas], [[{ type: "error", code: "Busy" }], []]);
});

test("the engine reads each quota as it is given, and none as the largest number", async t => {
  const file = small();
  const { seen, exports } = engine(file, { status: () => 8 });
  const { posted, send } = await worker(t, exports);
  await send({ type: "load", file, ...AUTO, context: DECLARED });
  posted.length = 0;
  const quotas = [1, 600, DECLARED, DECLARED + 1, 2 ** 40, 2 ** 63];
  for (const limit of quotas) await send(asked(limit));
  assert.deepEqual(seen.quotas.splice(0), quotas.map(BigInt));
  // No context is as long as what 64 bits do not hold.
  for (const limit of [undefined, 2 ** 64, 2 ** 100]) await send(asked(limit));
  assert.deepEqual(seen.quotas.splice(0), [NONE, NONE, NONE]);
  assert.deepEqual(posted.splice(0),
    Array(9).fill({ type: "done", stop: "context", tail: "", part: "answer", account: undefined }));
  // What is no count of tokens never reaches the engine.
  posted.length = 0;
  for (const limit of [0, -1, 1.5, NaN, "8", null]) await send(asked(limit));
  assert.deepEqual(posted, Array(6).fill({ type: "error", code: "InvalidPrompt" }));
  assert.deepEqual(seen.quotas, []);
});

test("the worker says which end came first, and takes no other answer for an end", async t => {
  const file = small();
  const ends = [0, 1, 8, 5, 99];
  const { exports } = engine(file, { status: () => ends.shift() });
  const { posted, send } = await worker(t, exports);
  await send({ type: "load", file, ...AUTO, context: DECLARED });
  posted.length = 0;
  while (ends.length) await send(asked(1));
  assert.deepEqual(posted.map(message => message.stop ?? message.code),
    ["limit", "eos", "context", "GenerationFailed", "GenerationFailed"]);
});
