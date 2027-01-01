// What the page keeps of a request before the worker sees it, without a model: a request that
// its context cannot hold costs no copy and no message. Run by module.mjs, on the same build.
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

const dir = resolve(process.argv[2] ?? "artifacts/web");
const { loadBonsai, BonsaiError } = await import(pathToFileURL(dir + "/index.mjs"));
const HEADER = 5;
const quota = { maxNewTokens: 1 };
class SizedBlob extends Blob {
  get size() { return 248302272; }
}
const refused = e => e instanceof BonsaiError && e.code === "InvalidPrompt" && !e.setting;

// A module whose engine counted `room` bytes for one request, and every byte that the page
// takes to encode one: each buffer that a text is written into.
async function page(t, room) {
  const sent = [];
  globalThis.Worker = class {
    postMessage(message) {
      sent.push(message);
      const reply = message.type === "load"
        ? { type: "ready", backend: "simd", context: message.context, room }
        : { type: "done", stop: "eos", tail: "", part: "answer" };
      queueMicrotask(() => this.onmessage({ data: reply }));
    }
    terminate() {}
  };
  t.after(() => { delete globalThis.Worker; });
  const model = await loadBonsai(new SizedBlob(), { backend: "auto", settings: { "kv-format": "f32" }, context: 8192 });
  const taken = [];
  const { encode, encodeInto } = TextEncoder.prototype;
  t.mock.method(TextEncoder.prototype, "encode", function (text) {
    const bytes = encode.call(this, text);
    taken.push(bytes.buffer.byteLength);
    return bytes;
  });
  t.mock.method(TextEncoder.prototype, "encodeInto", function (text, into) {
    taken.push(into.buffer.byteLength);
    return encodeInto.call(this, text, into);
  });
  sent.length = 0;
  return { model, sent, taken };
}

test("a request past what the context holds is refused by the page: no copy, no message", async t => {
  const room = 68096;
  const { model, sent, taken } = await page(t, room);
  const text = "a".repeat(1048576);
  const turns = Array(1024).fill({ role: "user", text: "a".repeat(1024) });
  for (const prompt of [text, turns, "a".repeat(room + 1), [{ role: "user", text: "a".repeat(room - HEADER + 1) }]]) {
    await assert.rejects(model.generate(prompt, quota), refused);
  }
  // Many empty messages are bounded by their headers alone.
  await assert.rejects(model.generate(Array(room).fill({ role: "user", text: "" }), quota), refused);
  assert.deepEqual([sent, taken], [[], []]);
  // The module is not closed by a refusal: a request that fits is served after it.
  await model.generate("a", quota);
  assert.deepEqual([...sent[0].input], [97]);
});

test("a text whose characters fit and whose bytes do not never reaches the worker", async t => {
  const room = 64;
  const { model, sent, taken } = await page(t, room);
  // Two, three and four bytes for each character, and a half of a pair, written as three.
  for (const [character, bytes] of [["é", 2], ["€", 3], ["😀", 4], ["\ud800", 3]]) {
    const most = Math.floor(room / bytes);
    await assert.rejects(model.generate(character.repeat(most + 1), quota), refused);
    await assert.rejects(model.generate([{ role: "user", text: character.repeat(most) }], quota), refused);
    assert.equal(sent.length, 0);
    await model.generate(character.repeat(most), quota);
    assert.deepEqual([...sent.pop().input], [...Buffer.from(character.repeat(most))]);
  }
  // What the page takes to encode a request never passes what the engine counted.
  assert.ok(taken.length && Math.max(...taken) <= room, `${Math.max(...taken)} bytes taken`);
});

test("a request of the exact size passes, past 65,536 bytes too, and no smaller bound is written", async t => {
  const room = 1089536;
  const { model, sent } = await page(t, room);
  for (const size of [65536, 65537, room]) {
    await model.generate("a".repeat(size), quota);
    await model.generate([{ role: "user", text: "a".repeat(size - HEADER) }], quota);
  }
  assert.deepEqual(sent.map(message => message.input.length), [65536, 65536, 65537, 65537, room, room]);
  await assert.rejects(model.generate("a".repeat(room + 1), quota), refused);
  assert.equal(sent.length, 6);
});

test("the bytes of a thinking are left to the engine: its template may leave them out", async t => {
  const room = 64;
  const { model, sent } = await page(t, room);
  const talk = thinking => [{ role: "user", text: "a" }, { role: "assistant", text: "b", thinking }, { role: "user", text: "c" }];
  await model.generate(talk("é".repeat(4 * room)), quota);
  assert.equal(sent.pop().input.length, 4 * HEADER + 3 + 8 * room);
  // Without a thinking the page knows that the context cannot hold it.
  await assert.rejects(model.generate([...talk(""), { role: "user", text: "a".repeat(room) }], quota), refused);
  assert.equal(sent.length, 0);
});

test("a bad message is refused before anything is encoded, wherever it stands", async t => {
  const { model, sent, taken } = await page(t, 1024);
  const good = { role: "user", text: "a" };
  for (const bad of [{ role: "tool", text: "a" }, { role: "user" }, null]) {
    await assert.rejects(model.generate([good, bad], quota), refused);
  }
  assert.deepEqual([sent, taken], [[], []]);
});
