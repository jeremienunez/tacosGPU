// The chat over the whole screen. It opens when the visitor goes to write, and
// closes with its button, Escape or the back button of the phone. Nothing moves
// in the document, so a download or an answer goes on across both views.
export class Full {
  // `outside` is the rest of the page, out of reach while the chat covers it.
  constructor(chat, outside, { page = document.body, past = history, view = globalThis.visualViewport, on = globalThis,
    up = () => scrollTo(0, 0) } = {}) {
    Object.assign(this, { chat, outside, page, past, up, on: false, pushed: false, onchange: null, onfit: null });
    // Loaded again from the full screen, the page starts on the site.
    if (past.state?.chat) past.replaceState(null, "");
    on.addEventListener("popstate", ({ state }) => {
      if (!state?.chat) return this.close();
      // Forward again, after a way out.
      this.pushed = true;
      this.set(true);
    });
    if (!view) return;
    // The keyboard of a phone takes the foot of the screen: the chat keeps the rest.
    const fit = () => {
      // Zoomed by hand, the view is smaller and there is no keyboard.
      if (view.scale > 1) return;
      page.style.setProperty("--view", `${view.height}px`);
      page.style.setProperty("--view-top", `${view.offsetTop}px`);
      this.onfit?.();
    };
    for (const name of ["resize", "scroll"]) view.addEventListener(name, fit);
    fit();
  }

  set(on) {
    if (on === this.on) return;
    // It grows from the place it had.
    const { top, left, right } = this.chat.getBoundingClientRect();
    const sides = [top, this.page.clientWidth - right, 0, left].map((side) => (side > 0 ? `${side}px` : "0"));
    this.page.style.setProperty("--from", sides.join(" "));
    this.on = on;
    this.page.classList.toggle("full", on);
    for (const node of this.outside) node.inert = on;
    this.onchange?.(on);
  }

  open() {
    if (this.on) return;
    this.set(true);
    try {
      this.past.pushState({ chat: true }, "");
      this.pushed = true;
    } catch {
      // A frame can refuse it: the button and Escape still close the chat.
      this.pushed = false;
    }
  }

  // The button and Escape take the same way as the back button of the phone.
  leave() {
    if (!this.on) return;
    if (this.pushed) this.past.back();
    else this.close();
  }

  close() {
    this.pushed = false;
    if (!this.on) return;
    this.set(false);
    this.chat.focus({ preventScroll: true });
    this.up();
  }
}
