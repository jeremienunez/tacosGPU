// A conversation whose model may think before it answers, without a model: what the page sends, what
// the worker tells the engine, and how the thinking comes back apart from the answer. Run by
// module.mjs, on the same build. The tokens are held by crates/tacosgpu-web/tests/conversation.rs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { answering, AUTO, engine, loadBonsai, refusal, SizedBlob, worker } from "./stand-in.mjs";

const turns = [{ role: "user", text: "Sky?" }];
// The records of a conversation: [role byte, text] of each.
function records(input) {
  const found = [];
  const view = new DataView(input.buffer, input.byteOffset, input.length);
  for (let at = 0; at < input.length;) {
    const size = view.getUint32(at + 1, true);
    found.push([input[at], new TextDecoder().decode(input.subarray(at + 5, at + 5 + size))]);
    at += 5 + size;
  }
  return found;
}

test("the page says whether the model thinks, and sends what the caller chose of it", async t => {
  const sent = answering(t, { thinks: true, room: 1024 });
  const model = await loadBonsai(new SizedBlob(), AUTO);
  assert.equal(model.thinks, true);
  for (const think of [undefined, true, false]) await model.generate(turns, { think });
  await model.generate(turns);
  assert.deepEqual(sent.slice(1).map(message => message.think), [undefined, true, false, undefined]);
  // A choice that is none, or that no conversation receives, is refused by its name.
  for (const think of [null, 0, 1, "on"]) {
    await assert.rejects(model.generate(turns, { think }), refusal("InvalidPrompt", "think"));
  }
  for (const prompt of ["Sky?", Uint32Array.of(1)]) {
    for (const think of [true, false]) {
      await assert.rejects(model.generate(prompt, { think }), refusal("InvalidPrompt", "think"));
    }
  }
  assert.equal(sent.length, 5);
});

test("what the model thought goes back in a record before its answer", async t => {
  const sent = answering(t, { thinks: true, room: 1024 });
  const model = await loadBonsai(new SizedBlob(), AUTO);
  const more = thinking => [{ role: "system", text: "Brief." }, ...turns, { role: "assistant", text: "Bleu é", thinking },
    { role: "user", text: "Why?" }];
  await model.generate(more("It is day.\n"));
  await model.generate(more(""));
  await model.generate(more(undefined));
  const [, thought, ...others] = sent.map(({ input }) => input && records(input));
  assert.deepEqual(thought, [[0, "Brief."], [1, "Sky?"], [3, "It is day.\n"], [2, "Bleu é"], [1, "Why?"]]);
  for (const plain of others) assert.deepEqual(plain, [[0, "Brief."], [1, "Sky?"], [2, "Bleu é"], [1, "Why?"]]);
  // An answer that the quota stopped before its first word still has its thinking.
  await model.generate([...turns, { role: "assistant", text: "", thinking: "It is" }, { role: "user", text: "Why?" }]);
  assert.deepEqual(records(sent[4].input), [[1, "Sky?"], [3, "It is"], [2, ""], [1, "Why?"]]);
  // A thinking is a text, and of the model alone.
  for (const bad of [{ role: "user", text: "a", thinking: "b" }, { role: "system", text: "a", thinking: "b" },
    { role: "assistant", text: "a", thinking: 1 }, { role: "assistant", text: "a", thinking: null },
    { role: "thinking", text: "a" }]) {
    await assert.rejects(model.generate([...turns, bad, ...turns]), refusal("InvalidPrompt"));
  }
  assert.equal(sent.length, 5);
});

test("the worker tells the engine the choice, and nothing when there is none", async t => {
  const file = new Blob([new Uint8Array(17)]);
  const { seen, exports } = engine(file, { thinks: true });
  const { posted, send } = await worker(t, exports);
  await send({ type: "load", file, ...AUTO, context: 1024 });
  assert.equal(posted[0].thinks, true);
  for (const think of [undefined, true, false]) {
    await send({ type: "generate", kind: "chat", input: Uint8Array.of(1, 1, 0, 0, 0, 97), limit: 1, think });
  }
  assert.deepEqual(seen.thinking, [0, 1, 2]);
});

test("the thinking comes apart from the answer, even when the quota cuts it", async t => {
  const file = new Blob([new Uint8Array(17)]);
  // Each answer: the pieces that the engine gives, and whether each one is thinking.
  const answers = [
    [[5, "It is ", 1], [6, "day.", 1], [7, "", 1], [8, "Blue", 0], [-1, "", 0]],
    [[5, "It is", 1], [-1, "\ufffd", 1]],
    [[8, "Blue", 0], [-1, "\ufffd", 0]],
  ];
  const { exports } = engine(file, { thinks: true, status: () => {
    for (const [id, text, thinking] of answers.shift()) {
      const bytes = new TextEncoder().encode(text);
      new Uint8Array(exports.memory.buffer).set(bytes);
      exports.page.fragment(id, 0, bytes.length, thinking);
    }
    return 0;
  } });
  const { posted, send } = await worker(t, exports);
  await send({ type: "load", file, ...AUTO, context: 1024 });
  const given = [];
  while (answers.length) {
    posted.length = 0;
    await send({ type: "generate", kind: "chat", input: Uint8Array.of(1, 1, 0, 0, 0, 97) });
    given.push([...posted]);
  }
  // The page hears what the worker posted.
  globalThis.Worker = class {
    postMessage(message) {
      const replies = message.type === "load" ? [{ type: "ready", backend: "simd", context: 1024, room: 1024, thinks: true }]
        : given.shift();
      queueMicrotask(() => replies.forEach(data => this.onmessage({ data })));
    }
    terminate() {}
  };
  t.after(() => { delete globalThis.Worker; });
  const model = await loadBonsai(new SizedBlob(), AUTO);
  const heard = [];
  const onToken = ({ id, text, part }) => heard.push([id, text, part]);
  const { text, thinking, tokens, stop } = await model.generate(turns, { onToken });
  assert.deepEqual([text, thinking, tokens, stop], ["Blue", "It is day.", 4, "limit"]);
  assert.deepEqual(heard, [[5, "It is ", "thinking"], [6, "day.", "thinking"], [7, "", "thinking"], [8, "Blue", "answer"]]);
  const cut = await model.generate(turns);
  assert.deepEqual([cut.text, cut.thinking, cut.tokens], ["", "It is\ufffd", 1]);
  const plain = await model.generate(turns, { think: false });
  assert.deepEqual([plain.text, plain.thinking, plain.tokens], ["Blue\ufffd", "", 1]);
});
