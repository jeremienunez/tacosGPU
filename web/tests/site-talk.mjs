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
  await talk.ask(engine, "two", {}, { think: true });
  assert.deepEqual(asked.at(-1), [["user: one", "assistant: 22", "user: two"], true]);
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

test("W140 · a refusal names the chosen model, its file and weight, and gives the engine's reason", async () => {
  const { say } = await load("chat/troubles.mjs");
  const model = { name: "Bonsai 2 9B", file: "Ternary-Bonsai-2-9B-PTQ1_0.gguf", bytes: 1997486976 };
  const of = (code, more) => say(Object.assign(new Error(code), { code, ...more }), model);
  assert.match(of("InvalidModel"), /Bonsai 2 9B\. Ternary-Bonsai-2-9B-PTQ1_0\.gguf weighs 1,997,486,976 bytes\.$/);
  assert.match(of("Unavailable"), /^Bonsai 2 9B .*Download Ternary-Bonsai-2-9B-PTQ1_0\.gguf, 1,997,486,976 bytes,/);
  const refused = ["ModelCut", "ModelTooLarge", "InvalidPrompt", "InvalidContext", "InvalidSetting", "InsufficientMemory",
    "DeviceLimits", "NoJSPI", "SoftwareCard", "BackendUnavailable"];
  for (const code of refused) assert.match(of(code, { setting: "backend" }), /Bonsai 2 9B/, code);
  // The engine's reason follows, as the engine words it, with the setting that it names.
  const memory = "kv-home: the card has no room for the 9 bytes of the KV, out of 7";
  assert.ok(of("InsufficientMemory", { setting: "kv-home", says: memory }).endsWith(` The engine says: ${memory}.`));
  const long = "the prompt has 9 tokens, and the context holds 8";
  assert.match(of("InvalidPrompt", { setting: "context", says: long }),
    new RegExp(`is too long.* The engine says: ${long} \\(setting: context\\)\\.$`));
  assert.match(of("InvalidPrompt", { setting: "think" }), /does not think before it answers.* Setting: think\.$/);
  assert.match(of("DeviceLost"), /graphics card stopped answering/);
  assert.equal(of("GenerationFailed"), "The answer stopped on an error. Send your message again.");
  assert.match(of("GenerationFailed", { says: "a score is infinite" }), /The engine says: a score is infinite\.$/);
  // A model whose file the page does not name: the sentences still read.
  for (const code of ["InvalidModel", "ModelCut", "Unavailable"])
    assert.doesNotMatch(say({ code }, { name: "Bonsai 1.7B", bytes: 1 }), /undefined/, code);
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

// The chat of the page on a fake one. Its reasoning asks for a thought and a short answer, its
// engine answers what `answer` gives for the messages and the options that it gets, and the
// view tells in `seen` what it was told. The clock is still: only the tests move it.
async function chat(t, answer) {
  const { get } = desk(t);
  const clock = { now: 0 };
  t.mock.method(performance, "now", () => clock.now);
  const { Chat } = await load("chat/chat.mjs");
  const { Dialogue } = await load("chat/dialogue.mjs");
  const [asked, seen] = [[], []];
  const view = {
    attach() {}, clear: () => seen.push("clear"), engine: () => seen.push("engine"), rings: { fit() {} },
    show: ({ offsets, done }) => done && seen.push(`show ${offsets.join(" ")}`.trim()),
  };
  const engine = {
    can: { context: 512 }, model: {},
    // Opening the engine takes a second: it is no part of the time of the answer.
    async open() { clock.now += 1000; },
    async generate(messages, options) {
      asked.push([messages, options]);
      return answer(messages, options);
    },
  };
  get("arch").focus = () => seen.push("rest");
  const own = Object.assign(Object.create(Chat.prototype), {
    view, engine, model: { name: "Bonsai 1.7B", bytes: 248302272 }, kept: true, stop: null,
    dialogue: new Dialogue(), full: { open() {}, on: false },
    reasoning: { request: () => ({ system: "Brief.", think: true }) },
    async fetch() { seen.push("fetch"); },
  });
  own.state("ready");
  return { own, get, asked, seen, clock, log: get("log"), field: get("message") };
}

// What stands in the note of the last exchange, and whether it offers to ask again.
function last(log) {
  const [acts, note] = log.children.at(-1).children.at(-1).children;
  return { note: note.textContent, again: !acts.children[1].hidden, words: log.children.at(-1).children[3].textContent };
}

test("W29 · a question goes from the field to its answer, and a refused one comes back", async (t) => {
  let code = null;
  const { own, get, log, field, asked, seen, clock } = await chat(t, (_messages, { onToken }) => {
    clock.now += 5;
    onToken({ id: 1, text: "Blue", part: "answer" });
    // Refused after its first token: what it wrote leaves no figure behind it.
    if (code) throw Object.assign(new Error(code), { code });
    return { text: "Blue", thinking: "", tokens: 1, stop: "eos" };
  });
  field.value = "What colour is the sky?";
  await own.send(field.value);
  // What the choice of the menu brings goes to the engine, with a way to stop it.
  const [messages, options] = asked.at(-1);
  assert.deepEqual(messages.map(({ role, text }) => [role, text]), [["system", "Brief."], ["user", "What colour is the sky?"]]);
  assert.deepEqual([options.think, options.signal instanceof AbortSignal], [true, true]);
  assert.deepEqual([log.childElementCount, last(log).words, field.value, get("console").dataset.state], [1, "Blue", "", "ready"]);
  assert.equal(get("console").dataset.talked, "yes");
  // The time of the engine is not that of the answer, and what it opened is shown again.
  assert.deepEqual(seen, ["engine", "show 5", "engine", "rest"]);

  // Refused: the exchange leaves the log, its words go back to the field, its figures go.
  code = "DeviceLost";
  seen.length = 0;
  await own.send("And the grass?", "a draft that stays");
  assert.deepEqual([log.childElementCount, field.value, get("console").dataset.state], [1, "a draft that stays", "ready"]);
  assert.match(get("trouble").textContent, /graphics card stopped answering/);
  assert.equal(get("console").dataset.talked, "yes");
  assert.deepEqual(seen, ["engine", "clear", "show", "engine", "rest"]);
  await own.send("And the sea?");
  assert.equal(field.value, "And the sea?");
  // The next answer clears what was said of the last one, and nothing was fetched.
  code = null;
  seen.length = 0;
  await own.send("And the sea?");
  assert.deepEqual([get("trouble").textContent, seen.includes("fetch"), log.childElementCount], ["", false, 2]);

  // Nothing goes out while an answer is being written, nor without words.
  get("console").dataset.state = "busy";
  await own.send("Wait.");
  get("console").dataset.state = "ready";
  await own.send("");
  assert.equal(log.childElementCount, 2);
});

test("W29 · a stopped answer stays, says that it is out of the context, and can be asked again", async (t) => {
  const { own, log, field } = await chat(t, (_messages, { onToken, signal }) => {
    onToken({ id: 1, text: "Blue", part: "answer" });
    // The reader presses Stop: only an engine that hears it ends there.
    own.stop.abort();
    if (signal?.aborted) throw Object.assign(new Error("Cancelled"), { code: "Cancelled" });
    return { text: "Blue sky", thinking: "", tokens: 2, stop: "eos" };
  });
  await own.send("What colour is the sky?");
  assert.deepEqual(last(log), { note: "Stopped, left out of the context", again: true, words: "Blue" });
  assert.deepEqual([own.dialogue.turns, field.value], [[], ""]);
});

test("W29 · the first question comes back when the model does not come", async (t) => {
  const { own, get, log, field, asked } = await chat(t, () => assert.fail("no engine to ask"));
  own.state("empty");
  await own.send("Say hello.");
  assert.deepEqual([log.childElementCount, field.value, get("console").dataset.talked, asked.length], [0, "Say hello.", "", 0]);
});

// The next tests describe what the chat does with a model that thinks. They are written first:
// each one fails until the part of the chat that it names is there.
const todo = "the code follows";

test("W36 · Think first asks a model that thinks for its thought, and the other modes refuse it", async (t) => {
  const { get } = desk(t);
  const { Reasoning, lengths, modes, ready, request } = await load("chat/reasoning.mjs");
  const [plain, thinking] = [{ context: 512, think: false }, { context: 512, think: true }];
  assert.deepEqual(modes.map(({ name }) => name), ["Direct", "Step by step", "Think first"]);
  assert.deepEqual(lengths.map(({ name }) => name), ["Full", "One sentence"]);
  // A model that does not think is asked nothing about it.
  assert.deepEqual(request({ mode: "direct", length: "full" }, plain), {});
  assert.deepEqual(request({ mode: "think", length: "full" }, plain), {});
  assert.match(request({ mode: "steps", length: "full" }, plain).system, /step by step/);
  assert.match(request({ mode: "direct", length: "short" }, plain).system, /one sentence/);
  assert.match(request({ mode: "steps", length: "short" }, plain).system, /step by step.*one sentence/);
  // One that does: Think first asks for the thought, the others refuse it. No budget of the page.
  assert.deepEqual(request({ mode: "think", length: "full" }, thinking), { think: true });
  assert.deepEqual(request({ mode: "direct", length: "full" }, thinking), { think: false });
  assert.deepEqual([request({ mode: "steps", length: "short" }, thinking).think, request({ mode: "think", length: "short" }, thinking).think], [false, true]);
  assert.deepEqual(modes.map((mode) => ready(mode, plain)), [true, true, false]);
  assert.deepEqual(modes.map((mode) => ready(mode, thinking)), [true, true, true]);
  // The menu offers the choice to the models that have it, and says why to the others.
  const reasoning = new Reasoning();
  const rows = () => get("mode-list").children.map((row) => [row.children[0].value, row.children[0].disabled, row.textContent]);
  reasoning.look(thinking);
  assert.deepEqual(rows().map(([id, closed]) => [id, closed]), [["direct", false], ["steps", false], ["think", false]]);
  const shown = () => [get("mode-list").children.map((row) => row.children[0].checked), get("mode-name").textContent];
  get("mode-menu").onchange({ target: { name: "mode", value: "think" } });
  // Another model from the menu, one that does not think: Direct stands in place of the choice.
  reasoning.look(plain);
  assert.deepEqual([...shown(), reasoning.request(plain)], [[true, false, false], "Direct", {}]);
  assert.deepEqual([rows()[2][1], rows()[2][2]], [true, "Think firstThis model does not think before it answers"]);
  // The choice was kept: it is back with a model that thinks.
  reasoning.look(thinking);
  assert.deepEqual([...shown(), reasoning.request(thinking)], [[false, false, true], "Think first", { think: true }]);
});

test("W36 · Think first holds from question to question, until the visitor takes it off", async (t) => {
  let fails = null;
  const { own, get, asked, log } = await chat(t, (_messages, { think, onToken }) => {
    if (think) onToken({ id: 1, text: "Hm.", part: "thinking" });
    const code = fails;
    fails = null;
    if (code) throw Object.assign(new Error(code), { code });
    onToken({ id: 2, text: "Yes.", part: "answer" });
    return { text: "Yes.", thinking: think ? "Hm." : "", tokens: think ? 2 : 1, stop: "eos" };
  });
  const { Reasoning } = await load("chat/reasoning.mjs");
  const [plain, thinking] = [{ context: 512, think: false }, { context: 512, think: true }];
  own.reasoning = new Reasoning();
  const use = (can) => {
    own.engine.can = can;
    own.reasoning.look(can);
  };
  const pick = (value) => get("mode-menu").onchange({ target: { name: "mode", value } });
  // What each exchange shows of its thought: its words and whether it is open, or nothing.
  const thoughts = () => log.children.map(({ children: [, thought] }) =>
    (thought.hidden ? null : [thought.children[1].textContent, thought.open]));
  const said = () => asked.at(-1)[1].think;

  use(thinking);
  pick("think");
  for (const question of ["one", "two", "three"]) await own.send(question);
  assert.deepEqual(asked.map(([, { think }]) => think), [true, true, true]);
  assert.deepEqual(thoughts(), [["Hm.", false], ["Hm.", false], ["Hm.", false]]);
  // Taken off: the model is told not to, and no thought is shown.
  pick("direct");
  await own.send("four");
  assert.deepEqual([said(), thoughts().at(-1)], [false, null]);

  // Chosen again, it holds through a new conversation, a stop, an error and another model.
  pick("think");
  own.fresh();
  await own.send("five");
  assert.equal(said(), true);
  fails = "Cancelled";
  await own.send("six");
  // The thought that was stopped stays open, until the next question.
  assert.deepEqual(thoughts().at(-1), ["Hm.", true]);
  await own.send("seven");
  assert.deepEqual([said(), thoughts().slice(-2)], [true, [["Hm.", false], ["Hm.", false]]]);
  fails = "DeviceLost";
  await own.send("eight");
  await own.send("nine");
  assert.equal(said(), true);
  use(plain);
  await own.send("ten");
  assert.deepEqual([said(), asked.at(-1)[0].some(({ role }) => role === "system")], [undefined, false]);
  use(thinking);
  await own.send("eleven");
  assert.deepEqual([said(), thoughts().at(-1)], [true, ["Hm.", false]]);
});

test("W140 · the thought is written apart with its count, and folds when the answer begins", async (t) => {
  const { frames } = desk(t);
  const { Turn } = await load("chat/turn.mjs");
  const { Writing } = await load("chat/writing.mjs");
  const turn = new Turn("What do I pay?");
  const writing = new Writing(turn, { show() {} });
  const { onToken } = writing.hooks();
  const draw = () => frames.splice(0).forEach((frame) => frame());
  const think = (text) => onToken({ id: 1, text, part: "thinking" });
  const say = (text) => onToken({ id: 2, text, part: "answer" });
  think("Four pens");
  think(", so 12.");
  draw();
  assert.deepEqual([turn.thought.hidden, turn.thought.open, turn.summary.textContent, turn.thinking.textContent],
    [false, true, "Thinking, 2 tokens", "Four pens, so 12."]);
  assert.equal(turn.words.hidden, true);
  // Closed by the reader while it is written, it stays closed: nothing opens it again.
  turn.thought.open = false;
  think("");
  draw();
  assert.deepEqual([turn.thought.open, turn.summary.textContent], [false, "Thinking, 3 tokens"]);
  turn.thought.open = true;
  // The answer begins: the thought folds with its last words, and a token without text does not.
  say("");
  assert.equal(turn.thought.open, true);
  think(" Done.");
  say("You pay 22.");
  draw();
  assert.deepEqual([turn.thought.open, turn.thinking.textContent], [false, "Four pens, so 12. Done."]);
  assert.match(turn.summary.textContent, /^Thought for [\d.]+ s$/);
  assert.equal(turn.words.dataset.said, "You pay 22.");
  // The reader opens it to read it: what comes after leaves it open, whole.
  turn.thought.open = true;
  say(" In all.");
  draw();
  writing.settle("Four pens, so 12. Done.");
  assert.deepEqual([turn.thought.open, turn.thinking.textContent], [true, "Four pens, so 12. Done."]);
});

test("W140 · cut or stopped while thinking, the page says so and shows no empty answer", async (t) => {
  let stop;
  const { own, log } = await chat(t, (_messages, { onToken }) => {
    onToken({ id: 1, text: "Four", part: "thinking" });
    onToken({ id: 2, text: " pens", part: "thinking" });
    if (stop === "Cancelled") throw Object.assign(new Error(stop), { code: stop });
    return { text: "", thinking: "Four pens", tokens: 2, stop };
  });
  own.engine.can = { context: 512, think: true };
  const seen = async (end, question) => {
    stop = end;
    await own.send(question);
    const [, thought, , words, , after] = log.children.at(-1).children;
    const [acts, note] = after.children;
    const [copy, again] = acts.children;
    assert.deepEqual([thought.hidden, thought.open, thought.children[0].textContent, thought.children[1].textContent],
      [false, true, "Thought, 2 tokens", "Four pens"], end);
    assert.deepEqual([words.hidden, copy.hidden, note.hidden], [true, true, false], end);
    return [note.textContent, again.hidden];
  };
  assert.deepEqual(await seen("context", "a"), ["cut at 2 tokens, at the end of the context, while it was still thinking", true]);
  assert.deepEqual(await seen("Cancelled", "b"), ["Stopped while it was thinking, left out of the context", false]);
  assert.match((await seen("eos", "c"))[0], /the model ended without an answer/);
});

// A model that thinks, behind a template that takes past thoughts away unless it `keeps` them. It
// counts one token a word, five around a message and seven to begin an answer.
function thinker({ context = 512, thought = 0, long = 0, keeps = false } = {}) {
  return {
    can: { context, think: true }, thought, long, asked: [],
    async open() {},
    async generate(turns, { think, onPrefill, onToken }) {
      const size = ({ text, thinking = "" }) => [text, keeps ? thinking : ""].join(" ").split(" ").filter(Boolean).length + 5;
      const input = turns.reduce((sum, turn) => sum + size(turn), 7);
      this.asked.push({ messages: turns.length, input });
      if (input > context) throw Object.assign(new Error("InvalidPrompt"), { code: "InvalidPrompt", setting: "context" });
      onPrefill?.(input);
      const planned = think === false ? 0 : this.thought;
      const tokens = Math.min(planned + this.long, context - input);
      const spent = Math.min(planned, tokens);
      for (let n = 0; n < tokens; n++) onToken?.({ id: n, text: "word ", part: n < spent ? "thinking" : "answer" });
      const stop = tokens === planned + this.long ? "eos" : "context";
      return { text: words(tokens - spent), thinking: words(spent), tokens, stop };
    },
  };
}

test("W140 · a thought goes back with its answer, and only to a model that thinks", async () => {
  const { Dialogue } = await load("chat/dialogue.mjs");
  const asked = [];
  const answers = [["22", "Four pens, so 12."], ["23", ""], ["24", ""]];
  const engine = (think, refusal) => ({
    can: { context: 512, think }, async open() {},
    async generate(turns, options) {
      asked.push([turns, options.think]);
      if (refusal) throw Object.assign(new Error(refusal.code), refusal);
      const [text, thinking] = answers.shift();
      return { text, thinking, tokens: 1, stop: "eos" };
    },
  });
  const talk = new Dialogue();
  await talk.ask(engine(true), "one", {}, { think: true });
  await talk.ask(engine(true), "two", {}, { think: false });
  const first = { role: "assistant", text: "22", thinking: "Four pens, so 12." };
  const [one, two] = [{ role: "user", text: "one" }, { role: "user", text: "two" }];
  assert.deepEqual(asked.at(-1), [[one, first, two], false]);
  // Another model from the menu, one that does not think: it refuses a thought, and gets none.
  await talk.ask(engine(false), "three");
  assert.deepEqual(asked.at(-1), [[one, { ...first, thinking: "" }, two, { role: "assistant", text: "23", thinking: "" },
    { role: "user", text: "three" }], undefined]);
  assert.equal(talk.turns[1].thinking, "Four pens, so 12.", "back to a model that thinks, they are still there");
  // A refusal of the choice is no matter of length: nothing leaves the conversation for it.
  const count = asked.length;
  await assert.rejects(talk.ask(engine(false, { code: "InvalidPrompt", setting: "think" }), "four", {}, { think: true }), { setting: "think" });
  assert.equal(asked.length, count + 1);
});

test("W140 · the tokens of a thought that the template takes away do not fill the context", async () => {
  const { Dialogue } = await load("chat/dialogue.mjs");
  const [engine, talk] = [thinker({ thought: 100, long: 20 }), new Dialogue()];
  const ask = () => talk.ask(engine, words(20), {}, { think: true });
  // Eight questions in a context of 512: each leaves its question and its answer, not its thought.
  for (let n = 1; n <= 8; n++) {
    const done = await ask();
    assert.deepEqual([done.dropped, done.tokens, done.stop], [0, 120, "eos"], `number ${n}`);
    // What the page counts for the conversation is what the next question will hold: 20 tokens of
    // the answer, and what the prompt of this one had.
    const held = talk.taken.reduce((sum, { size }) => sum + size, 0);
    assert.equal(held, engine.asked.at(-1).input + 20, `number ${n}`);
  }
  assert.equal((await ask()).dropped, 1);
});

test("W140 · a thought that is no longer asked takes no room from the conversation", async () => {
  const { Dialogue } = await load("chat/dialogue.mjs");
  const [engine, talk] = [thinker({ long: 20 }), new Dialogue()];
  await talk.ask(engine, words(20), {}, { think: false });
  engine.thought = 400;
  const long = await talk.ask(engine, words(20), {}, { think: true });
  assert.deepEqual([long.dropped, long.tokens], [0, 420]);
  // The mode is taken off: the next answer has no thought to make room for.
  const next = await talk.ask(engine, words(20), {}, { think: false });
  assert.deepEqual([next.dropped, next.tokens, engine.asked.at(-1).messages], [0, 20, 5]);
});

test("W140 · an answer that speaks of the marks of a thought is kept whole", async () => {
  const { Dialogue } = await load("chat/dialogue.mjs");
  const said = "Write your thought between <think> and </think>.";
  // A model that thinks, asked without its thought, then one that does not think.
  for (const think of [true, false]) {
    const asked = [];
    const engine = {
      can: { context: 512, think }, async open() {},
      async generate(turns) {
        asked.push(turns);
        return { text: said, thinking: "", tokens: 9, stop: "eos" };
      },
    };
    const talk = new Dialogue();
    const order = think ? { think: false } : {};
    assert.equal((await talk.ask(engine, "How do I mark a thought?", {}, order)).text, said);
    assert.equal((await talk.ask(engine, "Once more?", {}, order)).dropped, 0);
    assert.deepEqual(asked.at(-1)[1], { role: "assistant", text: said, thinking: "" });
  }
});
