// An engine for the tests of the page, without a model. It counts one token for each word, and
// adds those of a chat template: five around a message, seven to begin an answer, two less once
// that answer is in the conversation. It ends as the real one does: at the quota of the request,
// at the end of the text, then at the end of the context, and it says which. It refuses only a
// prompt that is longer than the context. W112 holds the real one to the same ends.
export const words = (count, word = "word") => Array(count).fill(word).join(" ");
const refusal = () => Object.assign(new Error("InvalidPrompt"), { code: "InvalidPrompt" });

// `long` is what the next answer takes when nothing cuts it, and `word` what it repeats.
export function counted({ context = 512, long = 0, word } = {}) {
  return {
    can: { context }, long, word, asked: [], opened: 0,
    async open() { this.opened++; },
    async generate(turns, { maxNewTokens, onPrefill }) {
      const input = turns.reduce((sum, { text }) => sum + text.split(" ").length + 5, 7);
      this.asked.push({ messages: turns.length, input, maxNewTokens });
      const room = context - input;
      if (room < 0) throw refusal();
      onPrefill?.(input);
      const tokens = Math.min(this.long, room, maxNewTokens ?? room);
      const stop = tokens === maxNewTokens ? "limit" : tokens === this.long ? "eos" : "context";
      return { text: words(tokens, this.word), tokens, stop };
    },
  };
}
