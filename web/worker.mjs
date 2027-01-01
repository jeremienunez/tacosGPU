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

// A function returning v128 with i32.const 0 followed by i8x16.splat.
function supportsSimd() {
  return WebAssembly.validate(Uint8Array.of(
    0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0,
    10, 8, 1, 6, 0, 65, 0, 253, 15, 11,
  ));
}

function prefill(tokens) {
  self.postMessage({ type: "prefill", tokens });
}

// Copy the text before returning to WASM.
// Re-read memory.buffer because allocations can detach earlier views.
function fragment(id, offset, length) {
  const text = decoder.decode(new Uint8Array(wasm.memory.buffer, offset >>> 0, length));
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

function fail(code, setting) {
  self.postMessage(setting ? { type: "error", code, setting } : { type: "error", code });
}

async function cpu(simd) {
  const name = simd ? "simd" : "scalar";
  const response = await fetch(new URL(name + ".wasm", import.meta.url), { credentials: "omit" });
  if (!response.ok) throw Error("BackendUnavailable");
  const result = await WebAssembly.instantiate(await response.arrayBuffer(), { env: { fragment, prefill, read } });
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
    // A context that is given is judged before the file is read.
    if (context !== undefined && !held(backend, context)) return unsupported();
  }
  if (!(file instanceof Blob)) return fail("InvalidModel");
  source = file;
  const status = wasm.load(BigInt(file.size));
  source = undefined;
  if (status !== 0) return fail(errors[status] ?? "InvalidModel");
  if (context === undefined) {
    // Nobody gave a context: it is the length that the file declares, whole, or a refusal.
    context = wasm.declared_context() >>> 0;
    if (!held(backend, context)) return unsupported();
  }
  if (device) {
    room = wasm.request_bytes() >>> 0;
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
  } else {
    // The rows of the context are taken now, or the module is not created: a context
    // outside the file or past the memory of the module is refused by its name.
    const refused = wasm.choose_context(context);
    if (refused !== 0) return fail(errors[refused] ?? "InvalidModel", CONTEXT);
    room = wasm.request_bytes() >>> 0;
  }
  // The page keeps the bytes that a request may send, and refuses a longer one itself.
  taken = ready.context = context;
  ready.room = room;
  state = "ready";
  self.postMessage(ready);
}

async function generate({ input, limit, chat }) {
  // The bytes of a request are bounded by what the engine counted for its context, and by
  // nothing written here. The page has checked them; the module is not entered on its word alone.
  if (!(input instanceof Uint8Array) || input.length === 0 || input.length > room ||
      !counted(limit)) return fail("InvalidPrompt");
  // Without a quota, or with one past the context, the whole context is asked for: the
  // generation goes to the end of the text or of the context, and says which.
  const quota = Math.min(limit ?? taken, taken);
  if (!device) {
    const offset = wasm.prompt_buffer(input.length) >>> 0;
    if (!offset) return fail("InvalidPrompt");
    new Uint8Array(wasm.memory.buffer, offset, input.length).set(input);
  }
  tail = "";
  const { status, gpu } = device
    ? await device.generate(input, quota, chat)
    : { status: (chat ? wasm.chat : wasm.generate)(input.length, quota) };
  const stop = stops[status];
  if (!stop) return fail(errors[status] ?? "GenerationFailed");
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
    if (device && ["DeviceLost", "GPUError"].includes(e.message)) return fail(e.message);
    fail(state === "loading" ? "BackendUnavailable" : "GenerationFailed");
  }
};
