// A conversation in a window of 512 tokens. The engine reads the whole of it
// for each answer. When it no longer fits, the oldest exchange goes first.
import { decodeRate } from "../measurements.mjs";

export const CONTEXT = 512;
export const LIMIT = 128;
const THINK_END = "</think>";

export class Dialogue {
  constructor() {
    this.turns = [];
  }

  // Give the question, take the answer. A refused or stopped question leaves
  // the turns as they were.
  async ask(engine, text, hooks = {}) {
    const question = { role: "user", text };
    for (let dropped = 0; ; dropped++) {
      const turns = [...this.turns.slice(2 * dropped), question];
      try {
        const answer = await engine.generate(turns, { ...hooks, maxNewTokens: LIMIT });
        // The chat template keeps only what follows a think block.
        const said = answer.text.split(THINK_END).at(-1);
        this.turns = [...turns, { role: "assistant", text: said }];
        return { ...answer, said, dropped };
      } catch (error) {
        if (error.code !== "InvalidPrompt" || turns.length === 1) throw error;
      }
    }
  }
}

// Times are in milliseconds since the question was sent.
export function figures({ input = 0, read = null, offsets = [] }) {
  const first = offsets[0] ?? null;
  const reading = first !== null && read !== null ? first - read : 0;
  return {
    first,
    speed: decodeRate(offsets),
    reading: reading > 0 ? (input * 1000) / reading : null,
    used: input + offsets.length,
  };
}
