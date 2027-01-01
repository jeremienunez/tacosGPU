// How the chat asks, writes and opens, under Node: the reasoning modes, the
// written form of an answer and the full screen. site-browser.mjs uses them in Chrome.
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { paper } from "./site-paper.mjs";

const site = resolve(process.env.TACOSGPU_SITE ?? new URL("../../artifacts/site", import.meta.url).pathname);
const load = (name) => import(pathToFileURL(`${site}/${name}`));

test("W36 · a mode is a system message, and Think first waits for the engine", async () => {
  const { lengths, modes, request, ready } = await load("chat/reasoning.mjs");
  const { NOW } = await load("chat/engine.mjs");
  assert.deepEqual(modes.map(({ name }) => name), ["Direct", "Step by step", "Think first"]);
  assert.deepEqual(lengths.map(({ name }) => name), ["Full", "One sentence"]);
  // The default changes nothing to what the engine gets today.
  assert.deepEqual(request({ mode: "direct", length: "full" }, NOW), {});
  assert.match(request({ mode: "steps", length: "full" }, NOW).system, /step by step/);
  assert.match(request({ mode: "direct", length: "short" }, NOW).system, /one sentence/);
  const both = request({ mode: "steps", length: "short" }, NOW).system;
  assert.match(both, /step by step.*one sentence/);
  // What the engine does not announce is closed, and asked for by nobody.
  assert.deepEqual(modes.map((mode) => ready(mode, NOW)), [true, true, false]);
  assert.deepEqual(request({ mode: "think", length: "full" }, NOW), {});
  const next = { ...NOW, think: { budget: [16, 64] } };
  assert.deepEqual(modes.map((mode) => ready(mode, next)), [true, true, true]);
  assert.deepEqual(request({ mode: "think", length: "full" }, next), { think: { budget: 64 } });
});

test("W36 · the system message goes with each question and stays out of the conversation", async () => {
  const { Dialogue } = await load("chat/dialogue.mjs");
  const refused = Object.assign(new Error("InvalidPrompt"), { code: "InvalidPrompt" });
  const asked = [];
  const engine = {
    room: 9,
    can: { context: 512 },
    async open() {},
    async generate(turns, options) {
      asked.push([turns.map(({ role, text }) => `${role}: ${text}`), options.think]);
      if (turns.length > this.room) throw refused;
      return { text: "22", tokens: 1, stop: "eos" };
    },
  };
  const talk = new Dialogue();
  await talk.ask(engine, "one", {}, { system: "Think step by step." });
  assert.deepEqual(asked.at(-1), [["system: Think step by step.", "user: one"], undefined]);
  await talk.ask(engine, "two", {}, { think: { budget: 32 } });
  assert.deepEqual(asked.at(-1), [["user: one", "assistant: 22", "user: two"], { budget: 32 }]);
  assert.deepEqual(talk.turns.map(({ role }) => role), ["user", "assistant", "user", "assistant"]);
  // A full window drops exchanges, never the system message.
  engine.room = 2;
  assert.equal((await talk.ask(engine, "three", {}, { system: "Brief." })).dropped, 2);
  assert.deepEqual(asked.at(-1)[0], ["system: Brief.", "user: three"]);
  engine.room = 0;
  await assert.rejects(talk.ask(engine, "four", {}, { system: "Brief." }), { code: "InvalidPrompt" });
});

test("W36 · the page takes what the engine announces, and the context that it holds", async () => {
  const { Engine, NOW } = await load("chat/engine.mjs");
  let closed = 0;
  let code = "Unsupported";
  const start = (can, held) => async (_file, { context }) => ({
    backend: "simd", context: held ?? context, ...(can && { can }),
    dispose() { closed++; },
    async generate() { throw Object.assign(new Error(code), { code }); },
  });
  const plain = new Engine(new Blob(["x"]), "simd", start());
  // What the page asks for until an engine is open: a context, and no quota.
  assert.deepEqual([plain.can, NOW], [NOW, { context: 512 }]);
  await plain.open();
  assert.deepEqual(plain.can, NOW);
  // The module that is open says what it holds, and the page follows it.
  const larger = new Engine(new Blob(["x"]), "simd", start(undefined, 2048));
  await larger.open();
  assert.deepEqual(larger.can, { context: 2048 });
  const next = new Engine(new Blob(["x"]), "simd", start({ think: { budget: [16, 256] } }));
  await next.open();
  assert.deepEqual(next.can, { context: 512, think: { budget: [16, 256] } });
  // A refused request leaves the worker open. Any other failure has closed it.
  await assert.rejects(next.generate([], {}), { code: "Unsupported" });
  assert.equal(closed, 0);
  code = "GPUError";
  await assert.rejects(next.generate([], {}), { code: "GPUError" });
  assert.equal(closed, 1);
  assert.deepEqual(next.can.think, { budget: [16, 256] }, "what it announced holds until it opens again");
});

// An engine that counts one token for each word, and adds those of a chat template: five around
// a message, seven to begin an answer, two less once that answer is in the conversation. It
// refuses as the real one does: when the question and its quota don't fit the context.
const refusal = () => Object.assign(new Error("InvalidPrompt"), { code: "InvalidPrompt" });
const words = (count) => Array(count).fill("word").join(" ");
function counted(backend, { context = 512 } = {}) {
  return {
    backend, can: { context }, long: 0, asked: [], opened: 0,
    async open() { this.opened++; },
    async generate(turns, { maxNewTokens, onPrefill }) {
      const input = turns.reduce((sum, { text }) => sum + text.split(" ").length + 5, 7);
      this.asked.push({ messages: turns.length, input, maxNewTokens });
      if (input + maxNewTokens > context) throw refusal();
      onPrefill?.(input);
      const tokens = Math.min(this.long, maxNewTokens);
      return { text: words(tokens), tokens, stop: this.long > maxNewTokens ? "limit" : "eos" };
    },
  };
}

test("W107 · an answer runs to the end of its text or of the context", async () => {
  const { Dialogue, notes } = await load("chat/dialogue.mjs");
  const said = (done) => notes(done).filter(Boolean);
  // A text that ends by itself is whole, far past the quota that the page had.
  for (const backend of ["webgpu", "simd", "scalar"]) {
    const engine = counted(backend);
    engine.long = 400;
    const done = await new Dialogue().ask(engine, words(20));
    assert.deepEqual([done.tokens, done.stop], [400, "eos"], backend);
    assert.deepEqual(said(done), []);
  }
  // One that does not end has the whole room on a graphics card: 512 less the 32 of the question.
  const card = counted("webgpu");
  card.long = 9999;
  const cut = await new Dialogue().ask(card, words(20));
  assert.deepEqual([cut.tokens, cut.left], [480, 0]);
  assert.deepEqual(said(cut), ["cut at 480 tokens, at the end of the context"]);
  // On the processor a refusal has a cost: few of them, and the answer misses fewer tokens
  // than the question takes. The page says how many.
  for (const length of [1, 20, 60, 200, 400, 490]) {
    const engine = counted("simd");
    engine.long = 9999;
    const done = await new Dialogue().ask(engine, words(length));
    const room = 512 - (length + 12);
    assert.equal(done.left, room - done.tokens);
    assert.ok(done.left < length + 12 && done.tokens >= room / 2, `${done.tokens} of ${room} for a question of ${length}`);
    assert.ok(engine.asked.length <= 17, `${engine.asked.length} requests`);
    assert.deepEqual(said(done), [`cut at ${done.tokens} tokens, ${done.left ? `${done.left} before` : "at"} the end of the context`]);
  }
});

test("W107 · the oldest exchanges leave for an answer as long as the longest, the last one stays", async () => {
  const { Dialogue } = await load("chat/dialogue.mjs");
  for (const backend of ["webgpu", "simd"]) {
    const engine = counted(backend);
    const talk = new Dialogue();
    const next = async (long, question = words(20)) => {
      engine.long = long;
      engine.asked = [];
      const done = await talk.ask(engine, question);
      return [done.dropped, engine.asked.at(-1).messages, done.tokens];
    };
    assert.deepEqual(await next(100), [0, 1, 100], backend);
    assert.deepEqual(await next(60), [0, 3, 60], backend);
    assert.deepEqual(await next(100), [0, 5, 100], backend);
    // 352 tokens of conversation and 32 of question leave room for an answer of 100.
    assert.deepEqual(await next(10), [0, 7, 10], backend);
    // Forty more do not. The oldest exchange goes, the two others stay.
    const [dropped, messages] = await next(100, words(60));
    assert.deepEqual([dropped, messages], [1, 7], backend);
    // What each exchange takes is known, and leaves with it. Only the question is not: no request
    // goes past the context by more than the question and what the template adds.
    for (const { input, maxNewTokens } of engine.asked)
      assert.ok(input + maxNewTokens <= 512 + 60 + 12, `${backend}: ${input} + ${maxNewTokens}`);
  }
  // After an answer that fills the context almost whole, what was just said stays in the
  // conversation, whatever room is left.
  for (const backend of ["webgpu", "simd"]) {
    const engine = counted(backend);
    const talk = new Dialogue();
    engine.long = 400;
    await talk.ask(engine, words(20));
    const done = await talk.ask(engine, words(20));
    assert.deepEqual([done.dropped, engine.asked.at(-1).messages], [0, 3], backend);
    assert.ok(done.tokens > 0 && done.tokens <= 50, `${done.tokens} tokens`);
    // Beside a question that leaves no room at all, it goes too.
    const last = await talk.ask(engine, words(450));
    assert.deepEqual([last.dropped, engine.asked.at(-1).messages], [2, 1], backend);
    const before = structuredClone(talk.turns);
    await assert.rejects(talk.ask(engine, words(600)), { code: "InvalidPrompt" });
    assert.deepEqual(talk.turns, before);
  }
});

test("W107 · an answer that the context cut does not take the room of the next one", async () => {
  const { Dialogue, notes } = await load("chat/dialogue.mjs");
  for (const backend of ["webgpu", "simd"]) {
    const engine = counted(backend);
    const start = (talk) => async (long, question = words(20)) => {
      engine.long = long;
      const done = await talk.ask(engine, question);
      return [done.dropped, engine.asked.at(-1).messages, done.tokens, notes(done)[1]];
    };
    // Cut beside a short exchange, it takes the context almost whole. The next question starts
    // without it rather than get the few tokens that are left, and the page says that nothing
    // of the conversation remains.
    let next = start(new Dialogue());
    await next(10);
    assert.ok((await next(9999))[2] > 400, backend);
    assert.deepEqual(await next(100), [2, 1, 100, "all earlier messages were dropped to make room"], backend);
    // Cut beside a long exchange, it stays once that one has left: another as long has its room.
    next = start(new Dialogue());
    await next(300);
    assert.ok((await next(9999))[2] <= 150, backend);
    assert.deepEqual(await next(60, "continue"), [1, 3, 60, "the oldest messages were dropped to make room"], backend);
  }
});

test("W107 · the time to the first word holds every request that the question took", async () => {
  const { Dialogue } = await load("chat/dialogue.mjs");
  const engine = counted("simd");
  engine.long = 5;
  const heard = [];
  await new Dialogue().ask(engine, words(60), { onReady: () => heard.push("ready"), onPrefill: (tokens) => heard.push(tokens) });
  assert.ok(engine.asked.length > 1);
  assert.deepEqual([heard, engine.opened], [["ready", 72], 1]);
});

test("W38 · lists and bold are read from Markdown, the rest stays text", async () => {
  const { blocks } = await load("chat/markdown.mjs");
  const plain = (text) => [{ bold: false, text }];
  assert.deepEqual(blocks("You pay **22 euros**."), [{ name: "p", lines: [[
    { bold: false, text: "You pay " }, { bold: true, text: "22 euros" }, { bold: false, text: "." }]] }]);
  const list = blocks("Here:\n1. **Pens:** 12\n\n2. Notebooks: 10\nTotal\n\n- a\n* b");
  assert.deepEqual(list.map(({ name, start, lines }) => [name, start, lines.length]),
    [["p", undefined, 1], ["ol", 1, 2], ["p", undefined, 1], ["ul", undefined, 2]]);
  assert.deepEqual(list[1].lines[0], [{ bold: true, text: "Pens:" }, { bold: false, text: " 12" }]);
  assert.equal(blocks("3. third")[0].start, 3);
  // Half written: the marks that are still open don't show.
  assert.deepEqual(blocks("You pay **22")[0].lines, [[{ bold: false, text: "You pay 22" }]]);
  // These are not bold.
  for (const text of ["2**3 and 4**5", "2 ** 3", "<b>x</b> [a](https://x.y)", "a * b * c", "-5 degrees"])
    assert.deepEqual(blocks(text), [{ name: "p", lines: [plain(text)] }], text);
  assert.deepEqual(blocks("one\ntwo\n\nthree").map(({ lines }) => lines), [[plain("one\ntwo")], [plain("three")]]);
  assert.deepEqual(blocks(" \n"), []);
});

test("W38 · the form is made of nodes, never of markup", async (t) => {
  const { node } = paper(t);
  const { form } = await load("chat/markdown.mjs");
  const [root, pen] = [node(), node()];
  form(root, "1. **Pens:** <i>12</i>\n2. Notebooks", pen);
  assert.equal(root.children.length, 1);
  assert.equal(root.textContent, "Pens: <i>12</i>Notebooks");
  assert.equal(root.children[0].children.at(-1).children.at(-1), pen, "the pen ends the last line");
  form(root, "", pen);
  assert.deepEqual(root.children, [pen]);
});

// A window with a history, a view and nothing else.
function window_() {
  const heard = {};
  const on = { addEventListener: (name, act) => (heard[name] = act) };
  const past = {
    states: [null],
    get state() { return this.states.at(-1); },
    pushState(state) { this.states.push(state); },
    replaceState(state) { this.states[this.states.length - 1] = state; },
    back() { this.states.pop(); heard.popstate({ state: this.state }); },
  };
  const classes = new Set();
  const style = {};
  const element = () => ({
    inert: false, focused: 0, focus() { this.focused++; },
    getBoundingClientRect: () => ({ top: 300, left: 100, right: 900 }),
    style: { setProperty: (name, value) => (style[name] = value) },
    classList: { toggle: (name, on) => (on ? classes.add(name) : classes.delete(name)) }, clientWidth: 1000,
  });
  const [chat, header, page] = [element(), element(), element()];
  const view = { height: 800, offsetTop: 0, scale: 1, addEventListener: (name, act) => (heard[`view ${name}`] = act) };
  return { heard, past, classes, style, chat, header, env: { page, past, view, on, up() {} }, view };
}

test("W37 · the button, Escape and the back button of the phone take one way out", async () => {
  const { Full } = await load("chat/full.mjs");
  const { past, classes, style, chat, header, env } = window_();
  const seen = [];
  const full = new Full(chat, [header], env);
  full.onchange = (on) => seen.push(on);
  assert.equal(full.on, false);
  full.leave();
  assert.deepEqual([past.states.length, seen], [1, []], "nothing to leave");
  full.open();
  full.open();
  assert.deepEqual([full.on, classes.has("full"), header.inert, past.states.length], [true, true, true, 2], "one step in the history");
  assert.equal(style["--from"], "300px 100px 0 100px", "it grows from the place it had");
  full.leave();
  assert.deepEqual([full.on, classes.has("full"), header.inert, past.states.length, chat.focused], [false, false, false, 1, 1]);
  full.open();
  past.back();
  assert.deepEqual([full.on, past.states.length, chat.focused], [false, 1, 2]);
  assert.deepEqual(seen, [true, false, true, false]);
  // A private frame can refuse the history: the chat opens and closes without it.
  past.pushState = () => { throw new Error("SecurityError"); };
  full.open();
  full.leave();
  assert.deepEqual([full.on, past.states.length], [false, 1]);
});

test("W37 · a page loaded again starts on the site, and the keyboard keeps its room", async () => {
  const { Full } = await load("chat/full.mjs");
  const { heard, past, style, chat, header, env, view } = window_();
  past.states = [null, { chat: true }];
  const full = new Full(chat, [header], env);
  assert.deepEqual([full.on, past.state], [false, null]);
  assert.equal(style["--view"], "800px");
  Object.assign(view, { height: 460, offsetTop: 12 });
  heard["view resize"]();
  assert.deepEqual([style["--view"], style["--view-top"]], ["460px", "12px"]);
  // A page that is zoomed by hand is not a keyboard.
  Object.assign(view, { height: 230, scale: 2 });
  heard["view resize"]();
  assert.equal(style["--view"], "460px");
});
