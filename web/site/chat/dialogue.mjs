// A conversation in the context of the engine, which reads the whole of it for each answer.
// When it no longer fits, the oldest exchange goes first.
import { decodeRate } from "../measurements.mjs";

// What a text may fill, and how the page says it.
const FULL = { context: "at the end of the context", memory: "as the graphics card has no memory for more" };
// A question that does not fit beside the conversation: in the context, or on the card. The
// refusal of another setting, such as the thought, says nothing of its length.
const tooLong = ({ code, setting = "context" }) =>
  code === "InsufficientMemory" || (code === "InvalidPrompt" && setting === "context");
// The conversation as the model takes it. A past answer goes back with its thought, empty when it
// has none: the engine then takes its whole text, whatever marks it holds. A model that does not
// think refuses a thought, and gets none.
const given = (turns, thinks) =>
  thinks ? turns : turns.map((turn) => (turn.role === "assistant" ? { ...turn, thinking: "" } : turn));
const length = (text) => new TextEncoder().encode(text).length;
const sum = (sizes) => sizes.reduce((all, size) => all + size, 0);
// The tokens that the answers had for each of their bytes.
const density = (taken) => sum(taken.map(({ answer }) => answer)) / Math.max(1, sum(taken.map(({ written }) => written)));

export class Dialogue {
  // `turns` holds the messages of the conversation, an answer with its thought. `taken` holds, for
  // each exchange, what the engine counted: its size in the context, the tokens of its question
  // (`asked`), of its answer with the thought, and of the thought alone, and whether the end of the
  // context cut that answer. Then the bytes of both, `bytes` for the question and `written` for the
  // answer.
  constructor() {
    Object.assign(this, { turns: [], taken: [] });
  }

  // The tokens that a question should take, which the engine counts only once it has it: those
  // that the questions before it would take with these bytes, and the middle one of them, so that
  // a message unlike the others changes little.
  expected(bytes) {
    const each = density(this.taken);
    const sizes = this.taken.map((one) => one.asked + (bytes - one.bytes) * each).sort((a, b) => a - b);
    return Math.max(0, sizes[(sizes.length - 1) >> 1] ?? 0);
  }

  // Give the question, take the answer. A refused or stopped question leaves
  // the turns as they were.
  // The system message goes in front each time and is not one of the turns.
  // The page gives no quota: an answer ends with its text or with the context.
  async ask(engine, text, hooks = {}, { system = "", think } = {}) {
    await engine.open(hooks.signal);
    hooks.onReady?.();
    const { context, think: thinks } = engine.can;
    const [bytes, front] = [length(text), length(system)];
    const expected = this.expected(bytes + front);
    const order = system ? [{ role: "system", text: system }] : [];
    let input, thought;
    const listen = {
      ...hooks,
      onPrefill: (tokens) => {
        input = tokens;
        hooks.onPrefill?.(tokens);
      },
      // The tokens of the thought are counted apart: a template may take a past thought away.
      onToken: (token) => {
        if (token.part === "thinking") thought++;
        hooks.onToken?.(token);
      },
    };
    for (let dropped = 0; ; dropped++) {
      const kept = this.taken.slice(dropped);
      const held = sum(kept.map(({ size }) => size));
      // An old exchange leaves rather than cut an answer as long as those of the conversation,
      // with their thoughts only when this question asks for one. The last one stays as long as
      // the question fits beside it, and the engine says so. But when its answer was cut for lack
      // of room, it leaves too rather than cut the next one.
      const may = kept.length > 1 || kept[0]?.cut;
      const longest = Math.max(1, ...kept.map((one) => one.answer - (think ? 0 : one.thought)));
      if (may && held + expected + longest > context) continue;
      const turns = [...this.turns.slice(2 * dropped), { role: "user", text }];
      [input, thought] = [0, 0];
      try {
        const answer = await engine.generate([...order, ...given(turns, thinks)],
          { ...listen, ...(think !== undefined && { think }) });
        const cut = Object.hasOwn(FULL, answer.stop);
        // The question took the whole context: no first token, as if it were too long.
        if (cut && !answer.tokens) throw Object.assign(new Error("InvalidPrompt"), { code: "InvalidPrompt" });
        const { thinking = "" } = answer;
        const one = { answer: answer.tokens, thought, written: length(answer.text) + length(thinking), cut, bytes };
        one.asked = input - held - front * density([...kept, one]);
        // The next question holds this exchange without its thought. A template that keeps it is
        // counted right again when the next question is read.
        one.size = one.asked + one.answer - thought;
        this.turns = [...turns, { role: "assistant", text: answer.text, thinking }];
        this.taken = [...kept, one];
        return { ...answer, dropped, kept: kept.length };
      } catch (error) {
        if (!tooLong(error) || !kept.length) throw error;
      }
    }
  }
}

// What to say under an answer: where it was cut, what left the conversation for it, and why
// there is no answer when the model only thought, or said nothing.
export const notes = ({ stop, tokens, dropped, kept, text = "", thinking = "" }) => {
  const early = thinking && !text.trim() ? ", while it was still thinking" : "";
  return [
    stop === "limit" && `cut at ${tokens} tokens${early}`,
    Object.hasOwn(FULL, stop) && `cut at ${tokens} tokens, ${FULL[stop]}${early}`,
    dropped > 0 && `${kept ? "the oldest" : "all earlier"} messages were dropped to make room`,
    stop === "eos" && !text.trim() && "the model ended without an answer",
  ];
};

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
