// A conversation in the context of the engine, which reads the whole of it for each answer.
// When it no longer fits, the oldest exchange goes first.
import { decodeRate } from "../measurements.mjs";

const THINK_END = "</think>";
const length = (text) => new TextEncoder().encode(text).length;
const sum = (sizes) => sizes.reduce((all, size) => all + size, 0);

export class Dialogue {
  // `taken` holds, for each exchange, what the engine counted: its size in the context, the
  // tokens of its question (`asked`) and of its answer, and whether the end of the context cut
  // that answer. Then the bytes of the question, and the tokens that the answer had for each byte.
  constructor() {
    Object.assign(this, { turns: [], taken: [] });
  }

  // The tokens that a question should take, which the engine counts only once it has it: as many
  // as the last one, and for each byte more, or of the system message, what the last answer had.
  expected(text, system) {
    const last = this.taken.at(-1);
    return last ? last.asked + (length(text) - last.bytes + length(system)) * last.rate : 0;
  }

  // Give the question, take the answer. A refused or stopped question leaves
  // the turns as they were.
  // The system message goes in front each time and is not one of the turns.
  // The page gives no quota: an answer ends with its text or with the context.
  async ask(engine, text, hooks = {}, { system = "", think } = {}) {
    await engine.open(hooks.signal);
    hooks.onReady?.();
    const { context } = engine.can;
    const expected = this.expected(text, system);
    const order = system ? [{ role: "system", text: system }] : [];
    let input = 0;
    const onPrefill = (tokens) => {
      input = tokens;
      hooks.onPrefill?.(tokens);
    };
    for (let dropped = 0; ; dropped++) {
      const kept = this.taken.slice(dropped);
      const held = sum(kept.map(({ size }) => size));
      // An old exchange leaves rather than cut an answer as long as those of the conversation.
      // The last one stays as long as the question fits beside it. But when the context cut its
      // answer, it leaves too rather than cut the next one shorter.
      const answers = kept.length > 1 || kept[0]?.cut ? kept.map(({ answer }) => answer) : [];
      if (kept.length && held + expected + Math.max(1, ...answers) > context) continue;
      const turns = [...this.turns.slice(2 * dropped), { role: "user", text }];
      try {
        const answer = await engine.generate([...order, ...turns], { ...hooks, onPrefill, ...(think && { think }) });
        const cut = answer.stop === "context";
        // The question took the whole context: no first token, as if it were too long.
        if (cut && !answer.tokens) throw Object.assign(new Error("InvalidPrompt"), { code: "InvalidPrompt" });
        // The chat template keeps only what follows a think block.
        const said = answer.text.split(THINK_END).at(-1);
        const rate = answer.tokens / Math.max(1, length(answer.text));
        const asked = input - held - length(system) * rate;
        this.turns = [...turns, { role: "assistant", text: said }];
        this.taken = [...kept, { size: asked + answer.tokens, asked, answer: answer.tokens, cut, bytes: length(text), rate }];
        return { ...answer, said, dropped, kept: kept.length };
      } catch (error) {
        if (error.code !== "InvalidPrompt" || !kept.length) throw error;
      }
    }
  }
}

// What to say under an answer: where it was cut, and what left the conversation for it.
export const notes = ({ stop, tokens, dropped, kept }) => [
  stop === "limit" && `cut at ${tokens} tokens`,
  stop === "context" && `cut at ${tokens} tokens, at the end of the context`,
  dropped > 0 && `${kept ? "the oldest" : "all earlier"} messages were dropped to make room`,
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
