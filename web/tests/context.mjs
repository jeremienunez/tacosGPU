// The context that a caller gives to the web module, without a model: what the page checks, what
// the worker asks of the engine, and what each refusal says. Run by module.mjs, on the same
// build. file-answers.mjs holds what happens when nobody gives one, and card.mjs what a graphics
// card changes.
import assert from "node:assert/strict";
import { test } from "node:test";
import { answering, AUTO, CARD, engine, loadBonsai, NO_ROOM, noWorker, OUTSIDE, refusal, SizedBlob,
  worker } from "./stand-in.mjs";

const CONTEXT = "context";
const small = () => new Blob([new Uint8Array(17)]);

test("refuse a context that is not a positive integer before creating a worker", async t => {
  noWorker(t);
  for (const given of [AUTO, { ...AUTO, backend: "scalar" }, CARD]) {
    for (const context of [0, -1, 1.5, NaN, Infinity, "512", null, {}]) {
      await assert.rejects(loadBonsai(new SizedBlob(), { ...given, context }),
        refusal("InvalidContext", CONTEXT));
    }
  }
});

test("the context goes to the worker once, as it is given", async t => {
  const sent = answering(t);
  const small = await loadBonsai(new SizedBlob(), { ...AUTO, context: 512 });
  const chosen = await loadBonsai(new SizedBlob(), { ...AUTO, context: 8192 });
  assert.deepEqual([small.context, chosen.context], [512, 8192]);
  await chosen.generate("a");
  assert.deepEqual(sent.map(message => message.context), [512, 8192, undefined]);
});

test("the worker takes the context asked, and the bytes of a request follow it", async t => {
  const file = small();
  const { seen, exports } = engine(file);
  const { posted, send } = await worker(t, exports);
  await send({ type: "load", file, ...AUTO, context: 1024 });
  assert.deepEqual(posted.splice(0), [{ type: "ready", backend: "scalar", context: 1024, room: 1024 * 3, thinks: false }]);
  assert.deepEqual(seen.contexts, [1024]);
  // The bytes of a request are bounded by what the engine counted for this context, and
  // by nothing written here: past 65,536 bytes a request is taken, past the count it is not.
  await send({ type: "generate", kind: "text", input: new Uint8Array(1024 * 3), limit: 1 });
  assert.deepEqual(posted.splice(0).map(message => message.type), ["done"]);
  await send({ type: "generate", kind: "text", input: new Uint8Array(1024 * 3 + 1), limit: 1 });
  assert.deepEqual(posted, [{ type: "error", code: "InvalidPrompt" }]);
  assert.equal(seen.quotas.length, 1);
  // The engine alone counts those of a conversation: a template may leave a thinking out.
  await send({ type: "generate", kind: "chat", input: new Uint8Array(1024 * 3 + 1), limit: 1 });
  assert.equal(seen.quotas.length, 2);
});

// One test for each case: the worker of a test keeps the state of its one creation.
for (const context of [0, -1, 1.5, "512", null]) {
  test(`with no count of tokens for a context (${context}) the worker creates nothing, and names it`, async t => {
    const file = small();
    const { seen, exports } = engine(file);
    const { posted, fetched, send } = await worker(t, exports);
    await send({ type: "load", file, ...AUTO, context });
    assert.deepEqual(posted, [{ type: "error", code: "InvalidContext", setting: CONTEXT }]);
    // No module is fetched, and the engine is asked for nothing.
    assert.deepEqual([fetched, seen.contexts], [[], []]);
  });
}

for (const refused of [NO_ROOM, OUTSIDE]) {
  const { code } = refused;
  test(code + " at creation names the setting, and no other context is tried", async t => {
    const file = small();
    const { seen, exports } = engine(file, { refused });
    const { posted, send } = await worker(t, exports);
    await send({ type: "load", file, ...AUTO, context: 32768 });
    assert.deepEqual(posted.splice(0), [{ type: "error", code, setting: CONTEXT }]);
    assert.deepEqual(seen.contexts, [32768]);
    // The module was not created: it serves nothing.
    await send({ type: "generate", kind: "text", input: Uint8Array.of(97), limit: 1 });
    assert.deepEqual([posted, seen.quotas], [[{ type: "error", code: "Busy" }], []]);
  });
}
