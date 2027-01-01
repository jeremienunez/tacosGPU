// A conversation in the window of the engine, 512 tokens today. The engine reads the whole of it
// for each answer. When it no longer fits, the oldest exchange goes first.
import { decodeRate } from "../measurements.mjs";

export const LIMIT = 128;
const THINK_END = "</think>";
const length = (text) => new TextEncoder().encode(text).length;
const sum = (counts) => counts.reduce((all, count) => all + count, 0);

export class Dialogue {
  // `taken` holds, for each exchange, the tokens that it takes in the context and those of its
  // question alone, as the engine counted them, the bytes of that question, and the tokens that
  // its answer had for each byte.
  constructor() {
    Object.assign(this, { turns: [], taken: [] });
  }

  // Give the question, take the answer. A refused or stopped question leaves
  // the turns as they were.
  // The system message goes in front each time and is not one of the turns.
  async ask(engine, text, hooks = {}, { system = "", think } = {}) {
    const { context, maxNewTokens } = engine.can;
    const order = system ? [{ role: "system", text: system }] : [];
    const question = { role: "user", text };
    // The engine counts a question once it reads it, and cuts the answer at the end of the
    // context. So the page expects what this one takes: as the last one, and for each byte more
    // what the last answer took.
    const last = this.taken.at(-1);
    const front = last ? length(system) * last.rate : 0;
    const expected = last ? front + last.asked + (length(text) - last.bytes) * last.rate : 0;
    for (let dropped = 0; ; dropped++) {
      const kept = this.taken.slice(dropped);
      const held = sum(kept.map(({ size }) => size));
      // An old exchange leaves rather than cut this answer short.
      if (kept.length && held + expected + maxNewTokens > context) continue;
      const turns = [...this.turns.slice(2 * dropped), question];
      let input = 0;
      const onPrefill = (tokens) => {
        input = tokens;
        hooks.onPrefill?.(tokens);
      };
      try {
        const answer = await engine.generate([...order, ...turns], { ...hooks, onPrefill, ...(think && { think }), maxNewTokens });
        // The chat template keeps only what follows a think block.
        const said = answer.text.split(THINK_END).at(-1);
        const rate = answer.tokens / Math.max(1, length(answer.text));
        const asked = input - held - length(system) * rate;
        this.turns = [...turns, { role: "assistant", text: said }];
        this.taken = [...kept, { size: asked + answer.tokens, asked, bytes: length(text), rate }];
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
