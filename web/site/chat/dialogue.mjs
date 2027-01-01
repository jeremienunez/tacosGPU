// A conversation in the context of the engine, which reads the whole of it for each answer.
// When it no longer fits, the oldest exchange goes first.
import { decodeRate } from "../measurements.mjs";

const THINK_END = "</think>";
// The path where a refusal costs next to nothing. On the processor each one reads the
// tokenizer of the model again.
const CARD = "webgpu";
const sum = (sizes) => sizes.reduce((all, size) => all + size, 0);

// The engine wants a quota with each request. It refuses one that does not fit beside the
// question, without saying how long the question is. So the page asks for the whole room, then
// for less at each refusal, down to the least that is worth an answer. On a graphics card, one
// token less: the answer has exactly the room that is left. On the processor the step doubles,
// then the room is halved: few requests, and an answer may be cut a little before the end.
export function* rooms(most, least, exact) {
  let room = most;
  for (let step = 1; room > least; step *= 2) {
    yield room;
    room = Math.max(least, room - (exact ? 1 : Math.min(step, Math.ceil(room / 2))));
  }
  if (room === least) yield room;
}

// The answer to these messages with the first quota that the engine takes, and the tokens that
// it counted before the answer. Null when it takes none.
async function answered(engine, messages, options, most, least) {
  let input = 0;
  const onPrefill = (tokens) => {
    input = tokens;
    options.onPrefill?.(tokens);
  };
  for (const maxNewTokens of rooms(most, least, engine.backend === CARD)) {
    try {
      return { ...(await engine.generate(messages, { ...options, onPrefill, maxNewTokens })), input };
    } catch (error) {
      if (error.code !== "InvalidPrompt") throw error;
    }
  }
  return null;
}

export class Dialogue {
  // `taken` holds, for each exchange, its size in the context, the tokens of its answer, and
  // whether the end of the context cut that answer.
  constructor() {
    Object.assign(this, { turns: [], taken: [] });
  }

  // Give the question, take the answer. A refused or stopped question leaves
  // the turns as they were.
  // The system message goes in front each time and is not one of the turns.
  async ask(engine, text, hooks = {}, { system, think } = {}) {
    await engine.open(hooks.signal);
    hooks.onReady?.();
    const { context } = engine.can;
    const order = system ? [{ role: "system", text: system }] : [];
    for (let dropped = 0; dropped <= this.taken.length; dropped++) {
      const turns = [...this.turns.slice(2 * dropped), { role: "user", text }];
      const kept = this.taken.slice(dropped);
      const held = sum(kept.map(({ size }) => size));
      // An old exchange leaves rather than cut an answer as long as those of the conversation.
      // The last one stays as long as the question fits beside it. But when the context cut its
      // answer, it leaves too rather than cut the next one shorter.
      const answers = kept.length > 1 || kept[0]?.cut ? kept.map(({ answer }) => answer) : [];
      const least = Math.max(1, ...answers);
      const answer = await answered(engine, [...order, ...turns], { ...hooks, ...(think && { think }) }, context - 1 - held, least);
      if (!answer) continue;
      // The chat template keeps only what follows a think block.
      const said = answer.text.split(THINK_END).at(-1);
      const used = answer.input + answer.tokens;
      this.turns = [...turns, { role: "assistant", text: said }];
      this.taken = [...kept, { size: used - held, answer: answer.tokens, cut: answer.stop === "limit" }];
      return { ...answer, said, dropped, kept: kept.length, left: context - used };
    }
    throw Object.assign(new Error("InvalidPrompt"), { code: "InvalidPrompt" });
  }
}

// What to say under an answer: where it was cut, and what left the conversation for it.
export const notes = ({ stop, tokens, left, dropped, kept }) => [
  stop === "limit" && `cut at ${tokens} tokens, ${left ? `${left} before` : "at"} the end of the context`,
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
