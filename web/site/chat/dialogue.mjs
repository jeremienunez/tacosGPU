// A conversation in the window of the engine, 512 tokens today. The engine reads the whole of it
// for each answer. When it no longer fits, the oldest exchange goes first.
import { decodeRate } from "../measurements.mjs";

export const LIMIT = 128;
const THINK_END = "</think>";

export class Dialogue {
  constructor() {
    // `full`: the end of the context cut the last answer.
    Object.assign(this, { turns: [], full: false });
  }

  // Give the question, take the answer. A refused or stopped question leaves
  // the turns as they were.
  // The system message goes in front each time and is not one of the turns.
  async ask(engine, text, hooks = {}, { system, think } = {}) {
    const maxNewTokens = engine.can?.maxNewTokens ?? LIMIT;
    const order = system ? [{ role: "system", text: system }] : [];
    const question = { role: "user", text };
    for (let dropped = this.full ? 1 : 0; ; dropped++) {
      const turns = [...this.turns.slice(2 * dropped), question];
      try {
        const answer = await engine.generate([...order, ...turns], { ...hooks, ...(think && { think }), maxNewTokens });
        // The chat template keeps only what follows a think block.
        const said = answer.text.split(THINK_END).at(-1);
        this.turns = [...turns, { role: "assistant", text: said }];
        this.full = answer.stop === "context";
        return { ...answer, said, dropped };
      } catch (error) {
        if (error.code !== "InvalidPrompt" || turns.length === 1) throw error;
      }
    }
  }
}

// What to say under an answer: where it was cut, and what left the conversation for it.
export const notes = ({ stop, dropped }, quota) => [
  stop === "limit" && `cut at ${quota} tokens`,
  stop === "context" && "cut at the end of the context",
  dropped > 0 && "the oldest messages were dropped to make room",
];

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
