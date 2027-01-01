// The buffers that a graphics card gave, by their numbers. These go on from the first buffer that
// was ever taken: one that is given back leaves its number to nobody.
export class CardBuffers {
  #device;
  #held = [];

  constructor(device) { this.#device = device; }

  of(number) { return this.#held[number]; }

  // Take every buffer, or none. One after the other: a card that is full is asked nothing more.
  // Gives the place of the one that found no room among those that were asked for.
  async take(wanted) {
    const { MAP_READ, COPY_DST, COPY_SRC, STORAGE } = GPUBufferUsage;
    const first = this.#held.length;
    for (const [place, [size, host]] of wanted.entries()) {
      const usage = host ? MAP_READ | COPY_DST : STORAGE | COPY_SRC | COPY_DST;
      this.#device.pushErrorScope("out-of-memory");
      this.#held.push(this.#device.createBuffer({ size, usage }));
      const full = await this.#device.popErrorScope().catch(() => null);
      if (!full) continue;
      for (const buffer of this.#held.splice(first)) buffer.destroy();
      return place;
    }
  }

  write(number, at, bytes, start, size) {
    this.#device.queue.writeBuffer(this.#held[number], at, bytes, start, size);
  }

  clear(numbers) {
    this.#ask((commands) => numbers.forEach((number) => commands.clearBuffer(this.#held[number])));
  }

  // From the start of one to the start of another.
  copy(from, into, size) {
    this.#ask((commands) => commands.copyBufferToBuffer(this.#held[from], 0, this.#held[into], 0, size));
  }

  // The card keeps its memory until it is done with what it was asked before.
  giveBack(number) {
    this.#held[number].destroy();
    this.#held[number] = undefined;
  }

  #ask(write) {
    const commands = this.#device.createCommandEncoder();
    write(commands);
    this.#device.queue.submit([commands.finish()]);
  }
}
