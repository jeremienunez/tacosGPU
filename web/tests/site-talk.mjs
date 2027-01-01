// How the chat asks, writes and opens, under Node: the reasoning modes, the
// written form of an answer and the full screen. site-browser.mjs uses them in Chrome.
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { counted, words } from "./site-engine.mjs";
import { desk, paper } from "./site-paper.mjs";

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
    // A refused request leaves the engine there. A card that fails does not.
    get closed() { return code === "GPUError"; },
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
  // The page opens another one only when the engine says that it is gone.
  await assert.rejects(next.generate([], {}), { code: "Unsupported" });
  assert.equal(closed, 0);
  code = "GPUError";
  await assert.rejects(next.generate([], {}), { code: "GPUError" });
  assert.equal(closed, 1);
  assert.deepEqual(next.can.think, { budget: [16, 256] }, "what it announced holds until it opens again");
});

test("W107 · an answer runs to the end of its text or of the context", async () => {
  const { Dialogue, notes } = await load("chat/dialogue.mjs");
  const said = (done) => notes(done).filter(Boolean);
  // A text that ends by itself is whole, far past the quota that the page had.
  const whole = await new Dialogue().ask(counted({ long: 400 }), words(20));
  assert.deepEqual([whole.tokens, whole.stop, said(whole)], [400, "eos", []]);
  // One that does not end has all the room beside the question and what the template adds. The
  // page asks once, and gives no quota.
  for (const length of [1, 20, 60, 200, 400, 490, 499]) {
    const engine = counted({ long: 9999 });
    const done = await new Dialogue().ask(engine, words(length));
    assert.deepEqual([done.tokens, done.stop], [512 - (length + 12), "context"]);
    assert.deepEqual(said(done), [`cut at ${done.tokens} tokens, at the end of the context`]);
    assert.deepEqual(engine.asked, [{ messages: 1, input: length + 12, maxNewTokens: undefined }]);
  }
  // A question that leaves no room for a first token is too long, like one that is refused.
  const talk = new Dialogue();
  for (const length of [500, 501]) await assert.rejects(talk.ask(counted({ long: 5 }), words(length)), { code: "InvalidPrompt" });
  assert.deepEqual([talk.turns, talk.taken], [[], []]);
  // The page asks for no other limit. An engine that has one is heard too.
  assert.deepEqual(said({ stop: "limit", tokens: 128, dropped: 0 }), ["cut at 128 tokens"]);
});

test("W107 · the oldest exchanges leave for an answer as long as the longest, the last one stays", async () => {
  const { Dialogue } = await load("chat/dialogue.mjs");
  const engine = counted();
  const talk = new Dialogue();
  const next = async (long, question = words(20)) => {
    Object.assign(engine, { long, asked: [] });
    const done = await talk.ask(engine, question);
    assert.equal(engine.asked.length, 1, "the page knew before it asked");
    return [done.dropped, engine.asked[0].messages, done.tokens];
  };
  assert.deepEqual(await next(100), [0, 1, 100]);
  assert.deepEqual(await next(60), [0, 3, 60]);
  assert.deepEqual(await next(100), [0, 5, 100]);
  // 352 tokens of conversation and 32 of question leave room for an answer of 100.
  assert.deepEqual(await next(10), [0, 7, 10]);
  // Forty more do not. The oldest exchange goes, the two others stay.
  assert.deepEqual(await next(100, words(60)), [1, 7, 100]);
  // In a larger context they all stay: the page asks the engine for its length.
  const [larger, other] = [counted({ context: 1024, long: 200 }), new Dialogue()];
  for (let n = 0; n < 4; n++) assert.equal((await other.ask(larger, words(20))).dropped, 0, `number ${n}`);
});

test("W107 · no answer is cut while an exchange older than the last one can leave", async () => {
  const { Dialogue } = await load("chat/dialogue.mjs");
  const system = "Give the answer in one sentence.";
  for (const order of [{}, { system }])
    for (const question of [1, 10, 20, 44, 90])
      for (const long of [30, 60, 100, 140]) {
        const [engine, talk] = [counted({ long }), new Dialogue()];
        const name = `question of ${question}, answer of ${long}, ${order.system ? "with" : "no"} system message`;
        for (let n = 0; n < 12; n++) {
          const heard = [];
          // The page keeps its count whether or not someone else listens to it.
          const hooks = n % 2 ? { onPrefill: (tokens) => heard.push(tokens) } : {};
          engine.asked = [];
          const done = await talk.ask(engine, words(question), hooks, order);
          const [{ input }] = engine.asked;
          assert.deepEqual([done.tokens, done.stop, engine.asked.length], [long, "eos", 1], `${name}, number ${n}`);
          assert.deepEqual(heard, n % 2 ? [input] : [], "a listener hears each count once");
          // None leaves before its turn: with one exchange more, this answer had not its room, but
          // for the seven tokens that the template adds once and the page counts with a question.
          if (done.dropped) assert.ok(input + question + 5 + long + 5 + long > 512 - 7, `${name}, number ${n}: too early`);
        }
      }
});

test("W107 · what was just said stays, and an answer that the context cut does not take the room of the next one", async () => {
  const { Dialogue, notes } = await load("chat/dialogue.mjs");
  const start = () => {
    const [engine, talk] = [counted(), new Dialogue()];
    const next = async (long, question = words(20)) => {
      Object.assign(engine, { long, asked: [] });
      const done = await talk.ask(engine, question);
      return [done.dropped, engine.asked.at(-1).messages, done.tokens, notes(done)[2] || undefined];
    };
    return { engine, talk, next };
  };
  // After an answer that fills the context almost whole, the last exchange stays whatever room
  // is left beside it.
  const { engine, talk, next } = start();
  await next(400);
  assert.deepEqual(await next(400), [0, 3, 50, undefined]);
  // Beside a question that leaves no room at all, it goes too.
  assert.deepEqual(await next(5, words(450)), [2, 1, 5, "all earlier messages were dropped to make room"]);
  // Too long alone, a question is refused, and the conversation stays as it was.
  const before = structuredClone([talk.turns, talk.taken]);
  await assert.rejects(talk.ask(engine, words(600)), { code: "InvalidPrompt" });
  assert.deepEqual([talk.turns, talk.taken], before);
  // Stopped or broken, it is not asked again, and nothing leaves.
  for (const code of ["Cancelled", "DeviceLost"]) {
    let asked = 0;
    const broken = { ...engine, async generate() { asked++; throw Object.assign(new Error(code), { code }); } };
    await assert.rejects(talk.ask(broken, words(20)), { code });
    assert.deepEqual([asked, talk.turns, talk.taken], [1, ...before]);
  }
  // Cut beside a short exchange, an answer takes the context almost whole. The next question
  // starts without it rather than get the few tokens that are left, and the page says that
  // nothing of the conversation remains.
  const short = start();
  await short.next(10);
  assert.deepEqual(await short.next(9999), [0, 3, 440, undefined]);
  assert.deepEqual(await short.next(100), [2, 1, 100, "all earlier messages were dropped to make room"]);
  // Cut beside a long exchange, it stays once that one has left: another as long has its room.
  const long = start();
  await long.next(300);
  assert.deepEqual(await long.next(9999), [0, 3, 150, undefined]);
  assert.deepEqual(await long.next(60, "continue"), [1, 3, 60, "the oldest messages were dropped to make room"]);
});

test("W107 · a card without memory for more leaves the room of the next question too", async () => {
  const { Dialogue, notes } = await load("chat/dialogue.mjs");
  const engine = Object.assign(counted(), { long: 30, asked: [] });
  const talk = new Dialogue();
  // A card that is full: it has the places of this many messages, and its texts stop there.
  const full = (most) => ({ ...engine, generate: async (messages, options) => {
    if (messages.length > most) throw Object.assign(new Error("InsufficientMemory"), { code: "InsufficientMemory" });
    return { ...await engine.generate(messages, options), stop: "memory" };
  } });
  await talk.ask(engine, words(20));
  const cut = await talk.ask(full(3), words(20));
  assert.deepEqual([cut.dropped, notes(cut)[1]],
    [0, `cut at ${cut.tokens} tokens, as the graphics card has no memory for more`]);
  // The exchange that it cut leaves with those before it, and a question alone is refused.
  assert.equal((await talk.ask(full(1), words(20))).dropped, 2);
  const before = structuredClone([talk.turns, talk.taken]);
  await assert.rejects(talk.ask(full(0), words(20)), { code: "InsufficientMemory" });
  assert.deepEqual([talk.turns, talk.taken], before);
});

test("W107 · nothing leaves because of one message unlike the others", async () => {
  const { Dialogue } = await load("chat/dialogue.mjs");
  // A digit is a token for its one byte. After an answer of one digit, the bytes of a long
  // question do not say that the last exchange has to go: the engine does.
  const [engine, talk] = [counted({ long: 1, word: "4" }), new Dialogue()];
  await talk.ask(engine, "2+2");
  Object.assign(engine, { long: 50, word: "word" });
  const long = await talk.ask(engine, words(300));
  assert.deepEqual([long.dropped, long.tokens], [0, 50]);
  // After a question in digits that took most of the context, a short one is still short. The
  // conversation holds 432 tokens, and an answer as long as the others fits beside it.
  const [other, next] = [counted({ long: 50 }), new Dialogue()];
  await next.ask(other, words(20));
  await next.ask(other, words(290, "7"));
  const short = await next.ask(other, "ok");
  assert.deepEqual([short.dropped, short.tokens, other.asked.at(-1).input], [0, 50, 443]);
});

test("W107 · a question longer than its bytes say leaves one exchange more, and the clock runs on", async () => {
  const { Dialogue } = await load("chat/dialogue.mjs");
  // One letter a word: more tokens for its bytes than the conversation had. Beside the last
  // exchange it does not fit, or leaves no room for a first token. Then it is asked alone.
  for (const letters of [150, 70]) {
    const [engine, talk] = [counted({ long: 400 }), new Dialogue()];
    await talk.ask(engine, words(20));
    Object.assign(engine, { long: 30, asked: [], opened: 0 });
    const heard = [];
    const hooks = { onReady: () => heard.push("ready"), onPrefill: (tokens) => heard.push(tokens) };
    const done = await talk.ask(engine, words(letters, "a"), hooks);
    assert.deepEqual([engine.asked.map(({ messages }) => messages), done.dropped, done.tokens], [[3, 1], 1, 30]);
    // The engine was ready once, before the first request.
    assert.deepEqual([heard[0], heard.at(-1), heard.filter((one) => one === "ready").length, engine.opened], ["ready", letters + 12, 1, 1]);
  }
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

// The chat of the page on a fake one: its view and its full screen do nothing, its engine answers
// what `answer` gives for the messages that it gets.
async function chat(t, answer) {
  const { get } = desk(t);
  const { Chat } = await load("chat/chat.mjs");
  const { Dialogue } = await load("chat/dialogue.mjs");
  const asked = [];
  const view = { attach() {}, clear() {}, show() {}, engine() {}, rings: { fit() {} } };
  const engine = {
    can: { context: 512 }, model: {},
    async open() {},
    async generate(messages, options) {
      asked.push(messages);
      return answer(messages, options);
    },
  };
  const own = Object.assign(Object.create(Chat.prototype), {
    view, engine, model: { name: "Bonsai 1.7B", bytes: 248302272 }, kept: true, stop: null,
    dialogue: new Dialogue(), full: { open() {}, on: false }, reasoning: { request: () => ({}) },
    async fetch() {},
  });
  own.state("ready");
  return { own, get, asked, log: get("log"), field: get("message") };
}

test("W29 · a question goes from the field to its answer, and a refused one comes back", async (t) => {
  let code = null;
  const { own, get, log, field } = await chat(t, (_messages, { onToken }) => {
    if (code) throw Object.assign(new Error(code), { code });
    onToken({ id: 1, text: "Blue", part: "answer" });
    return { text: "Blue", thinking: "", tokens: 1, stop: "eos" };
  });
  field.value = "What colour is the sky?";
  await own.send(field.value);
  assert.equal(log.childElementCount, 1);
  assert.equal(log.children[0].textContent.includes("Blue"), true);
  assert.deepEqual([field.value, get("console").dataset.state, get("console").dataset.talked], ["", "ready", "yes"]);

  // Refused: the exchange leaves the log and its words go back to the field.
  code = "DeviceLost";
  await own.send("And the grass?", "a draft that stays");
  assert.equal(log.childElementCount, 1);
  assert.equal(field.value, "a draft that stays");
  assert.match(get("trouble").textContent, /graphics card stopped answering/);
  assert.equal(get("console").dataset.state, "ready");
  await own.send("And the sea?");
  assert.equal(field.value, "And the sea?");

  // Nothing goes out while an answer is being written, nor without words.
  const before = log.childElementCount;
  get("console").dataset.state = "busy";
  await own.send("Wait.");
  get("console").dataset.state = "ready";
  await own.send("");
  assert.equal(log.childElementCount, before);
});

test("W29 · the first question comes back when the model does not come", async (t) => {
  const { own, get, log, field, asked } = await chat(t, () => assert.fail("no engine to ask"));
  own.state("empty");
  await own.send("Say hello.");
  assert.deepEqual([log.childElementCount, field.value, get("console").dataset.talked, asked.length], [0, "Say hello.", "", 0]);
});
