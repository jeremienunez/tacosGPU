// What card-browser.mjs runs in its page: the module of the proofs, on the card of the product.
// The adapter is surrounded: its device keeps every buffer that it creates, so that a proof can
// read them. web/gpu/card.mjs knows nothing of it.
import { BrowserCard } from "./gpu/card.mjs";
import { find } from "./gpu/find-card.mjs";

const { MAP_READ, COPY_DST } = GPUBufferUsage;
const { Suspending } = WebAssembly;
const decoder = new TextDecoder();

// The card that is open: what the browser says of it, its device, its buffers in the order that
// they were created, and those that were not given back, with their bytes. Then what it was asked:
// the times that it was waited for, and the calls of the module once it was there.
const fresh = () => ({ info: undefined, device: undefined, buffers: [], taken: new Set(), bytes: 0,
  waits: 0, asks: 0, closed: false, late: 0, full: false, lose: undefined });
let open = fresh();

// What goes wrong on the cards that come, and when: crates/tacosgpu-gpu/tests/support/judge/machine.rs
// numbers them.
const NO_ROOM = 1, ROOM = 2, LATE = 3, LOST = 4;
const mishap = { kind: 0, at: 0 };
const planted = (kind, at) => mishap.kind === kind && mishap.at === at;

// A fault to plant in the kernels, to see that a proof can fail: a text, and the one that takes
// its place. `planted` counts the shaders that had it.
const fault = { text: undefined, other: undefined, planted: 0 };

// The adapter that the browser gives, surrounded.
async function surrounded(options) {
  const adapter = await navigator.gpu.requestAdapter(options);
  if (!adapter) return adapter;
  const request = adapter.requestDevice.bind(adapter);
  adapter.requestDevice = async (asked) => {
    const device = await request(asked);
    const own = Object.assign(open, { info: adapter.info, device });
    const create = device.createBuffer.bind(device);
    device.createBuffer = (wanted) => {
      const buffer = create(wanted);
      const destroy = buffer.destroy.bind(buffer);
      buffer.destroy = () => {
        if (own.taken.delete(buffer)) own.bytes -= wanted.size;
        destroy();
      };
      own.full = planted(NO_ROOM, own.buffers.length);
      own.bytes += wanted.size;
      if (mishap.kind === ROOM && own.bytes > mishap.at) own.full = true;
      own.taken.add(buffer);
      own.buffers.push(buffer);
      return buffer;
    };
    // A full card says so to who watches for it: after the buffer, or after a later demand. The
    // three kinds that a demand watches for stand below the one of a buffer.
    const [watch, tell] = [device.pushErrorScope, device.popErrorScope].map((ask) => ask.bind(device));
    const watched = [];
    device.pushErrorScope = (kind) => { watched.push(kind); watch(kind); };
    device.popErrorScope = () => {
      const told = tell();
      const waits = watched.pop() === "out-of-memory" && watched.length < 3;
      if (waits) own.waits += 1;
      const full = own.full || (waits && planted(LATE, own.waits));
      own.full = false;
      return full ? told.then(() => new GPUOutOfMemoryError("planted: this card is full")) : told;
    };
    // A card that is closed gives everything back. One that is lost was not closed.
    const destroy = device.destroy.bind(device);
    own.lose = destroy;
    device.destroy = () => { own.taken.clear(); own.closed = true; destroy(); };
    // What the proofs create themselves is not one of them.
    device.createReader = create;
    if (fault.text) {
      const compile = device.createShaderModule.bind(device);
      device.createShaderModule = ({ code, ...others }) => {
        fault.planted += code.includes(fault.text);
        return compile({ code: code.replace(fault.text, () => fault.other), ...others });
      };
    }
    return device;
  };
  return adapter;
}

// The card of the product. One that the processor imitates is refused there: a page that is told
// to take it goes round that refusal, and nothing else.
async function another(software) {
  open = fresh();
  const { wgslLanguageFeatures } = navigator.gpu;
  if (!software) return find({ requestAdapter: surrounded, wgslLanguageFeatures });
  return new BrowserCard(await surrounded({}), wgslLanguageFeatures);
}

// The words of a buffer, from its byte `start` on.
async function read(buffer, start, size) {
  const { device, buffers } = open;
  const reader = device.createReader({ size, usage: MAP_READ | COPY_DST });
  const commands = device.createCommandEncoder();
  commands.copyBufferToBuffer(buffers[buffer], start, reader, 0, size);
  device.queue.submit([commands.finish()]);
  await reader.mapAsync(GPUMapMode.READ);
  const words = new Uint8Array(reader.getMappedRange()).slice();
  reader.destroy();
  return words;
}

// The imports of a card as they are before the module can wait for them.
function plain(card, memory) {
  WebAssembly.Suspending = function (ask) { return ask; };
  try {
    return card.imports(memory);
  } finally {
    WebAssembly.Suspending = Suspending;
  }
}

// One module, and the lines that it says. The product gives a module one card. A proof takes
// several, one after the other: each import goes to the last one.
async function start(module, software) {
  const lines = [];
  let exports, answers;
  const memory = () => exports.memory.buffer;
  const card = {};
  for (const [name, ask] of Object.entries(new BrowserCard().imports(memory))) {
    const pass = (...given) => {
      if (open.closed) open.late += 1;
      if (open.device) open.asks += 1;
      const answer = answers[name](...given);
      if (open.device && planted(LOST, open.asks)) open.lose();
      return answer;
    };
    card[name] = ask instanceof Suspending ? new Suspending(pass) : pass;
  }
  const page = {
    another: new Suspending(async () => { answers = plain(await another(software), memory); }),
    words: new Suspending(async (buffer, at, into, count) => {
      const words = await read(buffer, Number(at), 4 * count);
      new Uint8Array(memory(), into >>> 0, words.length).set(words);
    }),
    mishap: (kind, at) => void Object.assign(mishap, { kind, at: Number(at) }),
    asked: () => open.buffers.length,
    left: () => open.taken.size,
    late: () => open.late,
    say: (right, line, size) => {
      lines.push({ right: !!right, line: decoder.decode(new Uint8Array(memory(), line >>> 0, size)) });
    },
  };
  // The module of the product comes with its own imports: nothing here calls them.
  const env = new Proxy({}, { get: (_, name) => () => { throw Error("env." + name + " is not for a proof"); } });
  ({ exports } = await WebAssembly.instantiate(module, { card, page, env }));
  return { exports, lines };
}

const compiled = WebAssembly.compileStreaming(fetch("./proof.wasm"));

// The names of the proofs.
export async function names() {
  const { exports, lines } = await start(await compiled);
  exports.names();
  return lines.map(({ line }) => line);
}

// Run one proof, in a module of its own: the card that it ran on, and its lines. With `planted`, a
// text of the kernels and another, the kernels run with that fault.
export async function prove(at, software, planted) {
  Object.assign(fault, { text: planted?.[0], other: planted?.[1], planted: 0 });
  const { exports, lines } = await start(await compiled, software);
  const unheard = ({ reason }) => lines.push({ right: false, line: "nobody heard: " + reason });
  addEventListener("unhandledrejection", unheard);
  try {
    await WebAssembly.promising(exports.prove)(at);
  } catch (error) {
    lines.push({ right: false, line: "it stopped there: " + error });
  }
  mishap.kind = 0;
  removeEventListener("unhandledrejection", unheard);
  const { vendor, architecture, description, isFallbackAdapter } = open.info ?? {};
  const card = { vendor, architecture, description, isFallbackAdapter };
  return { card, lines, planted: fault.planted };
}
