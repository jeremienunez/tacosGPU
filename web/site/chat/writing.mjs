// One answer on its way: its words, the thought before them and the times of
// its tokens. The screen follows, with one repaint per frame at most.
export class Writing {
  // `begun` is called at the first token.
  constructor(turn, view, { think } = {}, begun = () => {}) {
    Object.assign(this, { turn, view, begun, budget: think?.budget, text: "", thought: "", thinks: 0, frame: 0 });
    this.run = { input: 0, read: null, offsets: [] };
    this.restart();
  }

  // The engine is open: the time that it took has its own figure.
  restart() {
    this.start = performance.now();
  }

  hooks() {
    const now = () => performance.now() - this.start;
    return {
      onPrefill: (tokens) => Object.assign(this.run, { input: tokens, read: now() }),
      onToken: ({ text, part }) => {
        const { offsets } = this.run;
        offsets.push(now());
        if (offsets.length === 1) this.begun();
        if (part === "thought") {
          this.thinks++;
          this.thought += text;
        } else {
          if (this.thinks && !this.text) this.turn.fold(offsets.at(-1) - offsets[0]);
          this.text += text;
        }
        this.paint();
      },
    };
  }

  paint() {
    this.frame ||= requestAnimationFrame(() => {
      this.frame = 0;
      if (this.text) this.turn.write(this.text);
      else this.turn.think(this.thought, this.thinks, this.budget);
      this.view.show(this.run);
    });
  }

  // Nothing more comes. A refused question leaves no figure behind it.
  end(refused) {
    cancelAnimationFrame(this.frame);
    if (refused) this.run.offsets = [];
    this.view.show({ ...this.run, done: true });
  }
}
