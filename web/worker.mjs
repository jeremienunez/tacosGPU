// Private to index.mjs. Only this worker receives model bytes or WASM memory.
// How a generation ends: its quota, the end of its text, a card without room for more of it, or the
// end of its context.
const stops = { 0: "limit", 1: "eos", 7: "memory", 8: "context" };
// What the page gives of the tokens of a request, and the export that reads it.
const inputs = { text: "generate", chat: "chat", ids: "ids" };
const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
let wasm;
// How an export is called: one that waits for a graphics card suspends the module.
let enter;
// What was left of a character at the end of a text, and the part that it belongs to.
let tail;
// The file, only while the engine reads it.
let source;
// The bytes that one request may send, as the engine counted them for its context. They are read
// once: the module is not entered while it waits for a card. No default is written here.
let room;
// Why the engine gives nothing, in its own words. It says so before it returns.
let reason;
// What held for the last request: the settings and who gave each one, where each block is computed,
// and what was asked of the card.
let account;
// Whether the page wants no more of the answer under way.
let stopped = false;

// A function returning v128 with i32.const 0 followed by i8x16.splat.
function supportsSimd() {
  return WebAssembly.validate(Uint8Array.of(
    0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0,
    10, 8, 1, 6, 0, 65, 0, 253, 15, 11,
  ));
}

// Copy the text before returning to WASM.
// Re-read memory.buffer because allocations can detach earlier views.
const said = (offset, length) => decoder.decode(new Uint8Array(wasm.memory.buffer, offset >>> 0, length));

// What the engine asks of its page, whatever computes.
const env = {
  prefill: (tokens) => self.postMessage({ type: "prefill", tokens }),
  fragment(id, offset, length, thinking) {
    const [text, part] = [said(offset, length), thinking ? "thinking" : "answer"];
    if (id < 0) tail = { tail: text, part };
    else self.postMessage({ type: "token", id, text, part });
  },
  // Lay the bytes of the file from `start` on at `offset`, and say how many there are. The engine
  // waits for them: it asks for each piece at its place, and never for the whole file. None means
  // that the file ended or that it cannot be read any more, and the engine refuses it with that reason.
  read(start, offset, length) {
    try {
      const from = Number(start);
      const piece = new FileReaderSync().readAsArrayBuffer(source.slice(from, from + length));
      new Uint8Array(wasm.memory.buffer, offset >>> 0, length).set(new Uint8Array(piece));
      return piece.byteLength;
    } catch {
      return 0;
    }
  },
  refused: (offset, length) => void (reason = JSON.parse(said(offset, length))),
  ended(offset, length) {
    const { settings, blocks, card } = JSON.parse(said(offset, length));
    // What a processor holds is the memory of the module, which never shrinks.
    account = { settings, blocks, ...(card ? { card } : { memory: wasm.memory.buffer.byteLength }) };
  },
  cancelled: () => stopped,
};

const fail = (code, setting, says, open) => self.postMessage({ type: "error", code,
  ...(setting && { setting }), ...(says && { says }), ...(account && { account }), ...(open && { open }) });

// The engine said why, and named the setting to change when one is the cause. A refusal whose code
// is one of `leaves` is marked: the engine stays usable, and the page keeps its model.
function refuse(otherwise, leaves = []) {
  const { code = otherwise, setting, says } = reason ?? {};
  reason = undefined;
  fail(code, setting, says, leaves.includes(code));
}

async function instantiate(name, more) {
  const response = await fetch(new URL(name + ".wasm", import.meta.url), { credentials: "omit" });
  if (!response.ok) throw Error("BackendUnavailable");
  const made = await WebAssembly.instantiate(await response.arrayBuffer(), { env, ...more });
  wasm = made.instance.exports;
}

async function processor(simd) {
  const name = simd ? "simd" : "scalar";
  await instantiate(name);
  if (Boolean(wasm.simd()) !== simd) throw Error("BackendUnavailable");
  enter = (call) => call;
  return name;
}

// Why this browser has no card for the engine, when it has none.
async function graphics() {
  const { find, CardFailure } = await import("./gpu/find-card.mjs");
  const card = await find(self.navigator.gpu).catch((e) => e);
  if (card instanceof CardFailure) return card.message;
  if (card instanceof Error) throw card;
  await instantiate("webgpu", { card: card.imports(() => wasm.memory.buffer) });
  enter = (call) => WebAssembly.promising(call);
}

// Lay bytes in the row that the engine lends for them, and say how many there are.
function lay(bytes) {
  const offset = wasm.prompt_buffer(bytes.length) >>> 0;
  if (!offset) throw Error("InsufficientMemory");
  new Uint8Array(wasm.memory.buffer, offset, bytes.length).set(bytes);
  return bytes.length;
}

// The settings of a model in the form that the engine reads, whatever computes: a line for each
// one that is given. The engine knows their names, and refuses by its name what it does not take.
const words = { true: "on", false: "off" };
const lines = (settings) => new TextEncoder().encode(Object.entries(settings)
  .filter(([, value]) => value !== undefined)
  .map(([name, value]) => `${name}=${words[value] ?? value}\n`).join(""));

// What opens the model. The processor stands in for a graphics card only where there is none, and
// only for a file that it serves: the page hears why. What the engine refuses, or the card, is
// refused, and nothing else is tried.
async function open({ size, backend }) {
  const fallback = backend === "webgpu" ? await graphics() : undefined;
  if (backend === "webgpu" && !fallback) return { backend };
  const opened = await processor(backend !== "scalar" && supportsSimd());
  if (!fallback) return { backend: opened };
  return wasm.takes(size) ? { backend: opened, fallback } : { refused: fallback };
}

// A count of tokens that the caller gave. Nobody has to give one: the file answers then.
const counted = (value) => value === undefined || (Number.isInteger(value) && value > 0);

async function load({ file, backend, context, settings }) {
  if (!counted(context)) return fail("InvalidContext", "context");
  const size = BigInt(file.size);
  const { refused, ...opened } = await open({ size, backend });
  if (refused) return fail(refused, "backend");
  // The processor that stands in for a card hears the one setting that it reads too, and not the
  // plan. Asked for itself it hears them all, and the engine refuses by its name what it does not take.
  const heard = opened.fallback ? { "kv-format": settings?.["kv-format"] } : settings;
  if (wasm.choose(lay(lines({ ...heard, context }))) !== 0) return refuse("InvalidSetting");
  source = file;
  // A context outside the file is refused by its name, and so is one whose requests have no room.
  // The places of a text are taken as it goes on.
  const status = await enter(wasm.load)(size);
  source = undefined;
  if (status !== 0) return refuse("InvalidModel");
  room = wasm.request_bytes() >>> 0;
  state = "ready";
  self.postMessage({ type: "ready", ...opened, room, thinks: Boolean(wasm.thinks()),
    context: context ?? wasm.declared_context() >>> 0 });
}

// A quota as the engine reads it, on 64 bits. Their largest number is none at all, and stands
// for those that they do not hold: no context is that long.
const quota = (limit) => (limit === undefined || limit >= 2 ** 64 ? 2n ** 64n - 1n : BigInt(limit));

// Whether the model thinks first, as the engine reads it: nothing said, asked, refused.
const thinks = (think) => (think === undefined ? 0 : think ? 1 : 2);

async function generate({ input, limit, kind, think }) {
  // The bytes of a request are bounded by what the engine counted for its context, and by
  // nothing written here. The page has checked them; the module is not entered on its word alone.
  // The engine counts those of a conversation: its template may leave a thinking out.
  if (!(input instanceof Uint8Array) || input.length === 0 || (kind !== "chat" && input.length > room) ||
      !counted(limit) || !Object.hasOwn(inputs, kind)) return fail("InvalidPrompt");
  tail = { tail: "", part: "answer" };
  account = undefined;
  stopped = false;
  const more = kind === "chat" ? [thinks(think)] : [];
  const stop = stops[await enter(wasm[inputs[kind]])(lay(input), quota(limit), ...more)];
  // A card without room for this request changes nothing: the next one is answered.
  if (!stop) return refuse("GenerationFailed", ["InsufficientMemory"]);
  self.postMessage({ type: "done", stop, ...tail, account });
}

let state = "empty";
self.onmessage = async ({ data }) => {
  // It is heard while the module waits for a card, and the engine asks for it at each submission.
  if (data.type === "cancel") return void (stopped = true);
  try {
    if (state === "empty" && data.type === "load") {
      state = "loading";
      await load(data);
    } else if (state === "ready" && data.type === "generate") {
      state = "generating";
      await generate(data);
      state = "ready";
    } else {
      fail("Busy");
    }
  } catch (e) {
    if (e.message === "InsufficientMemory") return fail(e.message);
    fail(state === "loading" ? "BackendUnavailable" : "GenerationFailed");
  }
};
