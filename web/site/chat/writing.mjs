// One answer on its way: its words, the thought before them and the times of
// its tokens. The screen follows, with one repaint per frame at most.
export class Writing {
  // `begun` is called at the first token.
  constructor(turn, view, begun = () => {}) {
    Object.assign(this, { turn, view, begun, text: "", thought: "", thinks: 0, frame: 0 });
    this.run = { input: 0, read: null, offsets: [] };
    this.restart();
  }

  // The engine is open: the time that it took has its own figure.
  restart() {
    this.start = performance.now();
  }

  // One token at a time, of the thought or of the answer. Its text is empty for a marker of the
  // chat template, and while a character waits for its end.
  hooks() {
    const now = () => performance.now() - this.start;
    return {
      onPrefill: (tokens) => Object.assign(this.run, { input: tokens, read: now() }),
      onToken: ({ text, part }) => {
        const { offsets } = this.run;
        offsets.push(now());
        if (offsets.length === 1) this.begun();
        if (part === "thinking") {
          this.thinks++;
          this.thought += text;
        } else {
          this.text += text;
          // The first words of the answer end the thought, which folds.
          if (this.thinks && !this.turn.folded && this.text.trim()) this.fold(offsets.at(-1) - offsets[0]);
        }
        this.paint();
      },
    };
  }

  fold(ms) {
    this.turn.think(this.thought, this.thinks);
    this.turn.fold(ms);
  }

  paint() {
    this.frame ||= requestAnimationFrame(() => {
      this.frame = 0;
      if (this.text.trim()) this.turn.write(this.text);
      else if (this.thinks) this.turn.think(this.thought, this.thinks);
      this.view.show(this.run);
    });
  }

  // Nothing more comes of the thought. Written whole, as the engine gives it or as it came: the
  // last frame may not have been drawn.
  settle(thought = this.thought) {
    if (!this.thinks) return;
    if (this.turn.folded) this.turn.rewrite(thought);
    else this.turn.think(thought, this.thinks);
  }

  // Nothing more comes. A refused question leaves no figure behind it.
  end(refused) {
    cancelAnimationFrame(this.frame);
    if (refused) this.run.offsets = [];
    this.view.show({ ...this.run, done: true });
  }
}
