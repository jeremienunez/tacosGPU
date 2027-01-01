// Private to index.mjs. Only this worker receives model bytes or WASM memory.
const errors = [null, null, "InvalidModel", "InvalidPrompt", "InsufficientMemory", "GenerationFailed",
  "InvalidContext", "UnsupportedContext", null, "ModelCut", "ModelTooLarge"];
// How a generation ends: its quota, the end of its text, or the end of its context.
const stops = { 0: "limit", 1: "eos", 8: "context" };
// The setting that a refusal of the context names.
const CONTEXT = "context";
const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
let wasm;
let device;
let tail;
// The file, only while the engine reads it.
let source;
// What the engine said when the module was created: its context, and the bytes that one
// request may send. They are read once, then: while the device serves, its module is suspended
// and must not be entered again. No default is written here.
let taken;
let room;
// Why the engine gives nothing, in its own words. It says so before it returns.
let reason;

// A function returning v128 with i32.const 0 followed by i8x16.splat.
function supportsSimd() {
  return WebAssembly.validate(Uint8Array.of(
    0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0,
    10, 8, 1, 6, 0, 65, 0, 253, 15, 11,
  ));
}

const prefill = (tokens) => self.postMessage({ type: "prefill", tokens });

// Copy the text before returning to WASM.
// Re-read memory.buffer because allocations can detach earlier views.
const said = (offset, length) => decoder.decode(new Uint8Array(wasm.memory.buffer, offset >>> 0, length));

function fragment(id, offset, length) {
  const text = said(offset, length);
  if (id < 0) tail = text;
  else self.postMessage({ type: "token", id, text });
}

// Lay the bytes of the file from `start` on at `offset`, and say how many there are. The engine
// waits for them: it asks for each piece at its place, and never for the whole file. None means
// that the file ended or that it cannot be read any more, and the engine refuses it with that reason.
function read(start, offset, length) {
  try {
    const from = Number(start);
    const piece = new FileReaderSync().readAsArrayBuffer(source.slice(from, from + length));
    new Uint8Array(wasm.memory.buffer, offset >>> 0, length).set(new Uint8Array(piece));
    return piece.byteLength;
  } catch {
    return 0;
  }
}

const refused = (offset, length) => void (reason = JSON.parse(said(offset, length)));

function fail(code, setting) {
  self.postMessage(setting ? { type: "error", code, setting } : { type: "error", code });
}

// `status` is no end. The reason of the engine names the setting to change, if one is the cause.
function refuse(status, otherwise) {
  fail(reason?.code ?? errors[status] ?? otherwise, reason?.setting);
  reason = undefined;
}

async function cpu(simd) {
  const name = simd ? "simd" : "scalar";
  const response = await fetch(new URL(name + ".wasm", import.meta.url), { credentials: "omit" });
  if (!response.ok) throw Error("BackendUnavailable");
  const result = await WebAssembly.instantiate(await response.arrayBuffer(), { env: { fragment, prefill, read, refused } });
  wasm = result.instance.exports;
  if (Boolean(wasm.simd()) !== simd) throw Error("BackendUnavailable");
  return name;
}

// A count of tokens that the caller gave. Nobody has to give one: the file answers then.
const counted = (value) => value === undefined || (Number.isInteger(value) && value > 0);

// Asked by name, the device serves only a context that its kernels hold, and the processor
// stands in for it only there. The module that is loaded gives their answer, whatever kept the
// device away: that refusal comes before every reason to fall back.
const held = (backend, context) =>
  backend !== "webgpu" || (device ? wasm.choose_context : wasm.device_admits)(context) === 0;

// Lay bytes in the row that the engine lends for them, and say how many there are.
function lay(bytes) {
  const offset = wasm.prompt_buffer(bytes.length) >>> 0;
  if (!offset) throw Error("InsufficientMemory");
  new Uint8Array(wasm.memory.buffer, offset, bytes.length).set(bytes);
  return bytes.length;
}

// The settings of a model in the form that the engine reads, whatever computes: a line for each
// one that is given. The engine knows their names, and refuses by its name what it does not take.
const lines = (settings) => new TextEncoder().encode(Object.entries(settings)
  .filter(([, value]) => value !== undefined).map(([name, value]) => `${name}=${value}\n`).join(""));

function unsupported() {
  device?.dispose();
  device = wasm = undefined;
  fail("UnsupportedContext", CONTEXT);
}

async function load({ file, backend, context, gpuBudgetBytes, precision, fallback }) {
  if (!counted(context)) return fail("InvalidContext", CONTEXT);
  const ready = { type: "ready" };
  if (fallback) ready.fallback = fallback;
  if (backend === "webgpu") {
    try {
      const { prepare } = await import("./gpu/generation.mjs");
      device = await prepare({ fragment, prefill, read }, gpuBudgetBytes, precision, context);
      wasm = device.wasm;
      ready.backend = backend;
    } catch (e) {
      // A context that the device does not hold is refused: neither the processor
      // nor another context stands in for it.
      if (e.message === "UnsupportedContext") return fail(e.message, CONTEXT);
      const reasons = ["NoJSPI", "InsufficientMemory", "DeviceLimits", "DeviceLost", "GPUError"];
      ready.fallback = reasons.includes(e.message) ? e.message : "BackendUnavailable";
    }
  }
  if (!device) {
    ready.backend = await cpu(backend !== "scalar" && supportsSimd());
    // A context that is given is judged before the file is read, as every setting is.
    if (context !== undefined && !held(backend, context)) return unsupported();
    const status = wasm.choose(lay(lines({ context })));
    if (status !== 0) return refuse(status, "InvalidSetting");
  }
  if (!(file instanceof Blob)) return fail("InvalidModel");
  source = file;
  const status = wasm.load(BigInt(file.size));
  source = undefined;
  // The memory of the context is taken with the file, or the module is not created: a context
  // outside the file or past the memory of the module is refused by its name.
  if (status !== 0) return refuse(status, "InvalidModel");
  if (context === undefined) {
    // Nobody gave a context: it is the length that the file declares, whole, or a refusal.
    context = wasm.declared_context() >>> 0;
    if (!held(backend, context)) return unsupported();
  }
  // The page keeps the bytes that a request may send, and refuses a longer one itself.
  taken = ready.context = context;
  room = ready.room = wasm.request_bytes() >>> 0;
  if (device) {
    try {
      await device.start();
    } catch (e) {
      // Initialization has not exposed any token. Release the failed GPU
      // instance before starting the normal verified CPU loader.
      device.dispose();
      device = wasm = undefined;
      if (e.message === "InvalidModel") return fail("InvalidModel");
      return load({ file, backend: "auto", context, fallback: e.message === "DeviceLost" ? "DeviceLost" : "GPUError" });
    }
  }
  state = "ready";
  self.postMessage(ready);
}

// A quota as the engine reads it, on 64 bits. Their largest number is none at all, and stands
// for those that they do not hold: no context is that long.
const quota = (limit) => (limit === undefined || limit >= 2 ** 64 ? 2n ** 64n - 1n : BigInt(limit));

async function generate({ input, limit, chat }) {
  // The bytes of a request are bounded by what the engine counted for its context, and by
  // nothing written here. The page has checked them; the module is not entered on its word alone.
  if (!(input instanceof Uint8Array) || input.length === 0 || input.length > room ||
      !counted(limit)) return fail("InvalidPrompt");
  tail = "";
  // Without a quota, or with one past the context, the whole context is asked for: the
  // generation goes to the end of the text or of the context, and says which.
  const { status, gpu } = device
    ? await device.generate(input, Math.min(limit ?? taken, taken), chat)
    : { status: (chat ? wasm.chat : wasm.generate)(lay(input), quota(limit)) };
  const stop = stops[status];
  if (!stop) return refuse(status, "GenerationFailed");
  self.postMessage({ type: "done", stop, tail, gpu });
}

let state = "empty";
self.onmessage = async ({ data }) => {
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
    const known = device ? ["DeviceLost", "GPUError"] : ["InsufficientMemory"];
    if (known.includes(e.message)) return fail(e.message);
    fail(state === "loading" ? "BackendUnavailable" : "GenerationFailed");
  }
};
