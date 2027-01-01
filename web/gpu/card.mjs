// The graphics card of a browser, driven as the engine asks: crates/tacosgpu-web/src/card/host.rs
// imports what `imports` gives. The engine counts everything. This file creates the buffers,
// compiles the kernels and submits the calls that it is told, by their numbers: it knows no model,
// no size and no kernel, and it decides nothing.

// What a demand that waits for the card answers. From NO_ROOM on, the card has no room for a
// buffer: what is added to it is the place of that buffer among those that were asked for.
const DONE = 0, LOST = 1, REFUSED = 2, NO_ROOM = 3;
// The last one is read first: a card without room also refuses what needed that room.
const WATCHED = ["internal", "validation", "out-of-memory"];
const decoder = new TextDecoder("utf-8", { fatal: true });
const encoder = new TextEncoder();

// It is opened once: after a refusal, another one is found, for another module.
export class BrowserCard {
  #adapter;
  #device;
  #lost = false;
  #closed = false;
  #said = "";
  #buffers = [];
  #kernels = [];
  #lists = [];
  // The submissions whose words are on their way, by the buffer that receives them.
  #flights = new Map();

  constructor(adapter) { this.#adapter = adapter; }

  // What the module of the engine imports under the name `card`. `memory` gives its memory, asked
  // again at each call: a module that grows leaves the old one.
  imports(memory) {
    const row = (Kind, start, count) => new Kind(memory(), start >>> 0, count);
    const text = (start, size) => decoder.decode(row(Uint8Array, start, size));
    const told = (start, size) => JSON.parse(text(start, size));
    const waits = (ask) => new WebAssembly.Suspending(ask);
    return {
      limit: (start, size) => this.#adapter.limits[text(start, size)] ?? NaN,
      has: (start, size) => this.#adapter.features.has(text(start, size)),
      open: waits((start, size) => this.#open(told(start, size))),
      take: waits((start, size) => this.#take(told(start, size))),
      write: (buffer, at, start, size) =>
        this.#device.queue.writeBuffer(this.#buffers[buffer], Number(at), memory(), start >>> 0, size),
      clear: (start, count) => this.#clear(row(Uint32Array, start, count)),
      settle: waits(() => this.#wait(this.#device.queue.onSubmittedWorkDone())),
      compile: waits((start, size) => this.#compile(told(start, size))),
      ready: (start, size) => this.#ready(told(start, size)),
      submit: (lists, count, parts, words, into) =>
        this.#submit(row(Uint32Array, lists, count), row(BigUint64Array, parts, words), into),
      read: waits(async (from, start, count) => {
        const status = await this.#land(from);
        if (status !== DONE) return status;
        const reader = this.#buffers[from];
        row(Uint32Array, start, count).set(new Uint32Array(reader.getMappedRange(0, 4 * count)));
        reader.unmap();
        return DONE;
      }),
      says: (start, room) => encoder.encodeInto(this.#said, row(Uint8Array, start, room)).written,
      close: () => this.close(),
    };
  }

  // Give back all that was taken. The card is not lost then: nobody waits for it any more.
  // A demand that waits at that time is answered as by a card that is lost.
  close() {
    this.#closed = true;
    this.#device?.destroy();
  }

  #refuse(error) {
    this.#said = error?.message ? `${error.constructor.name}: ${error.message}` : String(error);
    return REFUSED;
  }

  // From now on, keep what goes wrong for the next demand that waits.
  #watch() {
    for (const kind of WATCHED) this.#device.pushErrorScope(kind);
  }

  // Wait for `done`, and say what went wrong since the last time that the card was waited for.
  async #wait(done) {
    const device = this.#device;
    const errors = WATCHED.map(() => device.popErrorScope());
    this.#watch();
    const ends = await Promise.allSettled([done, ...errors]);
    const wrong = ends.slice(1).find(({ value }) => value)?.value ??
      ends.find(({ status }) => status === "rejected")?.reason;
    // A card that is lost breaks what waits for it, and says so a moment later.
    if (wrong && !this.#lost) await new Promise((resolve) => setTimeout(resolve));
    if (this.#lost || this.#closed) return LOST;
    return wrong ? this.#refuse(wrong) : DONE;
  }

  async #open({ limits, features }) {
    const asked = { requiredLimits: limits, requiredFeatures: features };
    try {
      this.#device = await this.#adapter.requestDevice(asked);
    } catch (error) {
      return this.#refuse(error);
    }
    this.#device.lost.then(() => { this.#lost = true; });
    // Closed while the browser was opening it: nobody else can give this card back.
    if (this.#closed) this.close();
    if (this.#closed) return LOST;
    this.#watch();
    return DONE;
  }

  // Take every buffer, or none. One after the other: a card that is full is asked nothing more.
  async #take(wanted) {
    const { MAP_READ, COPY_DST, COPY_SRC, STORAGE } = GPUBufferUsage;
    const first = this.#buffers.length;
    for (const [place, [size, host]] of wanted.entries()) {
      const usage = host ? MAP_READ | COPY_DST : STORAGE | COPY_SRC | COPY_DST;
      this.#device.pushErrorScope("out-of-memory");
      this.#buffers.push(this.#device.createBuffer({ size, usage }));
      const full = await this.#device.popErrorScope().catch(() => null);
      if (!full) continue;
      for (const buffer of this.#buffers.splice(first)) buffer.destroy();
      return NO_ROOM + place;
    }
    return this.#wait();
  }

  #clear(buffers) {
    const commands = this.#device.createCommandEncoder();
    for (const buffer of buffers) commands.clearBuffer(this.#buffers[buffer]);
    this.#device.queue.submit([commands.finish()]);
  }

  // Compile every kernel at once. Kernels that share a text share its module.
  async #compile({ texts, kernels }) {
    const device = this.#device;
    const modules = texts.map((code) => device.createShaderModule({ code }));
    const made = kernels.map(async ({ name, text, entry, constants, slots }) => {
      const entries = slots.map(([binding, written]) => ({
        binding,
        visibility: GPUShaderStage.COMPUTE,
        buffer: { type: written ? "storage" : "read-only-storage" },
      }));
      const layout = device.createBindGroupLayout({ label: name, entries });
      const pipeline = await device.createComputePipelineAsync({
        label: name,
        layout: device.createPipelineLayout({ bindGroupLayouts: [layout] }),
        compute: { module: modules[text], entryPoint: entry, constants },
      });
      return { pipeline, layout };
    });
    return this.#wait(Promise.all(made).then((kernels) => { this.#kernels = kernels; }));
  }

  #ready(calls) {
    const list = calls.map(([kernel, groups, given]) => {
      const { pipeline, layout } = this.#kernels[kernel];
      const entries = given.map(([binding, buffer, offset, size]) =>
        ({ binding, resource: { buffer: this.#buffers[buffer], offset, size } }));
      return { pipeline, groups, group: this.#device.createBindGroup({ layout, entries }) };
    });
    return this.#lists.push(list) - 1;
  }

  // Run the lists one after the other, then copy each part, a buffer, its start and its length,
  // behind the one before in the buffer `into`.
  #submit(lists, parts, into) {
    const commands = this.#device.createCommandEncoder();
    const pass = commands.beginComputePass();
    let running;
    for (const list of lists) {
      for (const { pipeline, groups, group } of this.#lists[list]) {
        if (pipeline !== running) pass.setPipeline(pipeline);
        running = pipeline;
        pass.setBindGroup(0, group);
        pass.dispatchWorkgroups(groups[0], groups[1]);
      }
    }
    pass.end();
    const reader = this.#buffers[into];
    let end = 0;
    for (let at = 0; at < parts.length; at += 3) {
      const [buffer, start, size] = Array.from(parts.subarray(at, at + 3), Number);
      commands.copyBufferToBuffer(this.#buffers[buffer], start, reader, end, size);
      end += size;
    }
    this.#device.queue.submit([commands.finish()]);
    if (end) this.#flights.set(into, this.#mapped(reader, end));
  }

  // Ask for the words at once: they are then on their way while the next calls run. Who lands
  // the flight hears of its failure, and nobody else has to.
  #mapped(reader, size) {
    const mapped = reader.mapAsync(GPUMapMode.READ, 0, size);
    mapped.catch(() => {});
    return mapped;
  }

  #land(from) {
    const flight = this.#flights.get(from) ?? Promise.reject(Error("nothing was sent there"));
    this.#flights.delete(from);
    return this.#wait(flight);
  }
}
