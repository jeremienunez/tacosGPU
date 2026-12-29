// The console: get the model, talk to it, stop it, start again.
import { Dialogue, LIMIT, figures } from "./dialogue.mjs";
import { Engine } from "./engine.mjs";
import { count, time } from "./kpi.mjs";
import { SIZE, download, forget, kept, saved } from "./model.mjs";
import { loader } from "./pictures.mjs";
import { say, troubles } from "./troubles.mjs";

const get = (id) => document.getElementById(id);
export class Chat {
  constructor(figuresView, text) {
    Object.assign(this, { view: figuresView, text, dialogue: new Dialogue(), engine: null, stop: null, path: "simd" });
    get("get").onclick = () => this.fetch();
    get("pick").onclick = get("other").onclick = () => get("file").click();
    get("file").onchange = () => {
      const [file] = get("file").files;
      get("file").value = "";
      if (file) this.open(file);
    };
    get("forget").onclick = async () => {
      await forget();
      this.reset();
      await this.look();
    };
    get("new").onclick = () => this.fresh();
    get("stop").onclick = () => this.stop?.abort();
    get("composer").onsubmit = (event) => {
      event.preventDefault();
      this.send(get("message").value.trim());
    };
    get("message").onkeydown = (event) => {
      if (event.key !== "Enter" || event.shiftKey || event.isComposing) return;
      event.preventDefault();
      get("composer").requestSubmit();
    };
    get("ideas").onclick = ({ target }) => {
      if (target.tagName === "BUTTON") this.send(target.textContent);
    };
    this.state("empty");
    this.progress(0);
  }

  // `data-state` on the console decides what CSS shows.
  state(name, status) {
    get("console").dataset.state = name;
    get("status").textContent = status ?? { empty: "No model yet", ready: "Ready", busy: "Writing" }[name];
    get("message").disabled = get("send").disabled = name !== "ready";
    get("new").disabled = name !== "ready";
  }

  progress(share) {
    get("loader").innerHTML = loader(share, this.text);
  }

  trouble(message = "") {
    get("trouble").textContent = message;
  }

  reset() {
    this.engine?.close();
    this.engine = null;
    this.fresh();
    this.state("empty");
    this.progress(0);
  }

  fresh() {
    this.dialogue = new Dialogue();
    get("log").replaceChildren();
    get("console").dataset.talked = "";
    this.trouble();
    this.view.clear();
  }

  // The browser may hold the file from an earlier visit.
  async look() {
    this.kept = await kept();
    get("get").textContent = this.kept ? "Open the saved model" : "Get the model, 237 MiB";
    get("forget").hidden = !this.kept;
  }

  async fetch() {
    const stop = (this.stop = new AbortController());
    this.trouble();
    this.state("loading", "Downloading");
    let shown = 0;
    try {
      const file = (await saved()) ?? await download((size) => {
        const mib = Math.floor(size / 1048576);
        if (mib === shown) return;
        shown = mib;
        this.progress(size / SIZE);
        get("status").textContent = `Downloading, ${mib} of 237 MiB`;
      }, stop.signal);
      await this.look();
      await this.open(file);
    } catch {
      this.state("empty");
      this.progress(0);
      if (!stop.signal.aborted) this.trouble(troubles.Unavailable);
    }
  }

  async open(file) {
    this.stop = null;
    this.engine?.close();
    this.trouble();
    this.state("opening", "Checking the file and starting the engine");
    this.progress(1);
    const engine = (this.engine = new Engine(file, this.path));
    try {
      await engine.open();
      this.view.engine(engine);
      this.state("ready");
      get("message").focus({ preventScroll: true });
    } catch (error) {
      this.engine = null;
      this.state("empty");
      this.progress(0);
      this.trouble(say(error));
    }
  }

  turn(who, text) {
    const item = document.createElement("li");
    item.className = who;
    const words = document.createElement("p");
    words.textContent = text;
    const note = document.createElement("small");
    item.append(words, note);
    get("log").append(item);
    get("log").scrollTop = get("log").scrollHeight;
    return { item, words, note };
  }

  async send(text) {
    if (!text || get("console").dataset.state !== "ready") return;
    this.trouble();
    get("message").value = "";
    get("console").dataset.talked = "yes";
    const asked = this.turn("you", text);
    const answer = this.turn("bonsai", "");
    const stop = (this.stop = new AbortController());
    let start = performance.now();
    const run = { input: 0, read: null, offsets: [] };
    let written = "";
    this.state("busy", this.engine.model ? "Reading" : "Restarting the engine");
    const finish = (extra) => {
      const { speed } = figures(run);
      const parts = [`${run.offsets.length} tokens`, speed && `${count(speed, 1)} tok/s`,
        run.offsets.length && `first in ${time(run.offsets[0])}`, ...extra];
      answer.note.textContent = parts.filter(Boolean).join(" · ");
    };
    try {
      const done = await this.dialogue.ask(this.engine, text, {
        signal: stop.signal,
        onReady: () => {
          // Loading time has its own figure.
          start = performance.now();
          this.view.engine(this.engine);
        },
        onPrefill: (tokens) => Object.assign(run, { input: tokens, read: performance.now() - start }),
        onToken: ({ text: piece }) => {
          run.offsets.push(performance.now() - start);
          written += piece;
          answer.words.textContent = written;
          get("log").scrollTop = get("log").scrollHeight;
          if (run.offsets.length === 1) this.state("busy");
          this.paint(run, written);
        },
      });
      answer.words.textContent = done.said.trim();
      finish([done.stop === "limit" && `cut at ${LIMIT} tokens`,
        done.dropped > 0 && "the oldest messages were dropped to make room"]);
    } catch (error) {
      if (error.code === "Cancelled") finish(["stopped, and left out of the conversation"]);
      else {
        // Give the message back rather than lose it.
        asked.item.remove();
        answer.item.remove();
        get("message").value = text;
        this.trouble(say(error));
      }
    }
    this.view.show(run, written);
    this.view.engine(this.engine);
    this.state("ready");
    get("message").focus({ preventScroll: true });
  }

  // At most one repaint of the figures per frame.
  paint(run, written) {
    if (this.frame) return;
    this.frame = requestAnimationFrame(() => {
      this.frame = 0;
      this.view.show(run, written);
    });
  }
}
