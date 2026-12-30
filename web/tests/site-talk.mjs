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
    can: { context: 512, maxNewTokens: 64 },
    async generate(turns, options) {
      asked.push([turns.map(({ role, text }) => `${role}: ${text}`), options.think, options.maxNewTokens]);
      if (turns.length > this.room) throw refused;
      return { text: "22", tokens: 1, stop: "eos" };
    },
  };
  const talk = new Dialogue();
  await talk.ask(engine, "one", {}, { system: "Think step by step." });
  assert.deepEqual(asked.at(-1), [["system: Think step by step.", "user: one"], undefined, 64]);
  await talk.ask(engine, "two", {}, { think: { budget: 32 } });
  assert.deepEqual(asked.at(-1), [["user: one", "assistant: 22", "user: two"], { budget: 32 }, 64]);
  assert.deepEqual(talk.turns.map(({ role }) => role), ["user", "assistant", "user", "assistant"]);
  // A full window drops exchanges, never the system message.
  engine.room = 2;
  assert.equal((await talk.ask(engine, "three", {}, { system: "Brief." })).dropped, 2);
  assert.deepEqual(asked.at(-1)[0], ["system: Brief.", "user: three"]);
  engine.room = 0;
  await assert.rejects(talk.ask(engine, "four", {}, { system: "Brief." }), { code: "InvalidPrompt" });
});

test("W36 · the page takes what the engine announces, and today's limits without it", async () => {
  const { Engine, NOW } = await load("chat/engine.mjs");
  let closed = 0;
  let code = "Unsupported";
  const start = (can) => async () => ({
    backend: "simd", ...(can && { can }),
    dispose() { closed++; },
    async generate() { throw Object.assign(new Error(code), { code }); },
  });
  const plain = new Engine(new Blob(["x"]), "simd", start());
  assert.deepEqual(plain.can, NOW);
  assert.deepEqual([NOW.context, NOW.maxNewTokens, NOW.think], [512, 128, undefined]);
  const next = new Engine(new Blob(["x"]), "simd", start({ maxNewTokens: 512, think: { budget: [16, 256] } }));
  await next.open();
  assert.deepEqual(next.can, { context: 512, maxNewTokens: 512, think: { budget: [16, 256] } });
  // A refused request leaves the worker open. Any other failure has closed it.
  await assert.rejects(next.generate([], {}), { code: "Unsupported" });
  assert.equal(closed, 0);
  code = "GPUError";
  await assert.rejects(next.generate([], {}), { code: "GPUError" });
  assert.equal(closed, 1);
  assert.equal(next.can.maxNewTokens, 512, "what it announced holds until it opens again");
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
