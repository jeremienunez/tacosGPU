// Keep the line being written above the message field, unless the reader has
// scrolled away. The page scrolls, not the console, so an answer is never boxed.
export class Follow {
  constructor(log, dock, on = globalThis) {
    Object.assign(this, { log, dock, active: true });
    on.addEventListener("wheel", ({ deltaY }) => { if (deltaY < 0) this.active = false; }, { passive: true });
    on.addEventListener("touchmove", () => { this.active = false; }, { passive: true });
  }

  start() {
    this.active = true;
    this.step();
  }

  step() {
    const hidden = this.log.getBoundingClientRect().bottom - this.dock.getBoundingClientRect().top;
    if (this.active && hidden > 0) scrollBy(0, hidden);
  }
}
