// The console: get the model, talk to it, stop it, start again.
//
// - chat.mjs: the controls of the console and its states.
// - model.mjs: the model file, from its repository, the browser or the disk.
// - engine.mjs: the engine of web/index.mjs, opened again after a stop.
// - dialogue.mjs: the turns that fit the context, and the figures of an answer.
// - figures.mjs: these figures on screen. rings.mjs: three of them as gauges.
// - turn.mjs: one exchange on screen. follow.mjs: keeps its last line in view.
// - troubles.mjs: failures in words.
import { Dialogue, LIMIT } from "./dialogue.mjs";
import { Engine } from "./engine.mjs";
import { Follow } from "./follow.mjs";
import { Turn } from "./turn.mjs";
import { SIZE, download, forget, kept, saved } from "./model.mjs";
import { MIB } from "../machine.mjs";
import { say, troubles } from "./troubles.mjs";

const get = (id) => document.getElementById(id);
export class Chat {
  constructor(view) {
    Object.assign(this, { view, follow: new Follow(get("log"), get("composer")), dialogue: new Dialogue(), engine: null, stop: null, path: "simd" });
    get("get").onclick = () => this.fetch();
    get("pick").onclick = () => get("file").click();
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
  }

  // `data-state` on the console decides what CSS shows.
  state(name, status) {
    get("console").dataset.state = name;
    get("status").textContent = status ?? { empty: "No model yet", ready: "Ready", busy: "Writing" }[name] ?? "";
    // The first message can come before the model: it starts the download.
    get("send").disabled = get("message").disabled = !["empty", "ready"].includes(name);
    get("new").disabled = name !== "ready";
    get("get").disabled = name !== "empty";
    get("pick").disabled = get("forget").disabled = !["empty", "ready"].includes(name);
  }

  trouble(message = "") {
    get("trouble").textContent = message;
  }

  reset() {
    this.engine?.close();
    this.engine = null;
    this.fresh();
    this.state("empty");
  }

  fresh() {
    this.dialogue = new Dialogue();
    // The figures stand inside the last answer: take them back first.
    this.view.clear();
    get("log").replaceChildren();
    get("console").dataset.talked = "";
    this.trouble();
  }

  // The browser may hold the file from an earlier visit.
  async look() {
    this.kept = await kept();
    get("get").textContent = this.kept ? "Open the saved model" : "Load Bonsai 1.7B, 237 MiB";
    get("forget").hidden = !this.kept;
  }

  async fetch() {
    const stop = (this.stop = new AbortController());
    this.trouble();
    this.state("loading", "Downloading");
    let shown = 0;
    try {
      const file = (await saved()) ?? await download((size) => {
        const mib = Math.floor(size / MIB);
        if (mib === shown) return;
        shown = mib;
        this.view.progress(size / SIZE, mib);
        get("status").textContent = `Hugging Face, prism-ml: ${mib} of 237 MiB`;
      }, stop.signal);
      await this.look();
      await this.open(file);
    } catch {
      this.state("empty");
      this.view.show({ offsets: [] });
      if (!stop.signal.aborted) this.trouble(troubles.Unavailable);
    }
  }

  async open(file) {
    this.stop = null;
    this.engine?.close();
    this.trouble();
    this.state("opening", "Checking the SHA-256 and starting the engine");
    const engine = (this.engine = new Engine(file, this.path));
    try {
      await engine.open();
      this.view.engine(engine);
      this.view.show({ offsets: [] });
      this.state("ready");
      get("message").focus({ preventScroll: true });
    } catch (error) {
      this.engine = null;
      this.state("empty");
      this.trouble(say(error));
    }
  }

  async send(text) {
    if (!text) return;
    const state = () => get("console").dataset.state;
    if (!["empty", "ready"].includes(state())) return;
    get("message").value = "";
    get("console").dataset.talked = "yes";
    const turn = new Turn(text);
    if (state() === "empty") await this.fetch();
    if (state() !== "ready") return this.giveBack(turn, text);
    this.trouble();
    this.view.attach(turn.item);
    this.follow.start();
    const stop = (this.stop = new AbortController());
    let start = performance.now();
    const run = { input: 0, read: null, offsets: [] };
    let written = "";
    this.state("busy", this.engine.model ? "Reading" : "Restarting the engine");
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
          if (run.offsets.length === 1) this.state("busy");
          this.paint(run, turn, written);
        },
      });
      written = done.said.trim();
      turn.end(written, [done.stop === "limit" && `cut at ${LIMIT} tokens`,
        done.dropped > 0 && "the oldest messages were dropped to make room"]);
    } catch (error) {
      if (error.code === "Cancelled") turn.end(written, ["Stopped, left out of the context"]);
      else {
        this.view.clear();
        this.giveBack(turn, text);
        [run.offsets, written] = [[], ""];
        this.trouble(say(error));
      }
    }
    cancelAnimationFrame(this.frame);
    this.frame = 0;
    this.view.show({ ...run, done: true }, written);
    this.view.engine(this.engine);
    this.state("ready");
    get("message").focus({ preventScroll: true });
  }

  // Give the message back rather than lose it.
  giveBack(turn, text) {
    turn.remove();
    if (!get("log").childElementCount) get("console").dataset.talked = "";
    get("message").value = text;
  }

  // At most one repaint per frame.
  paint(run, turn, written) {
    if (this.frame) return;
    this.frame = requestAnimationFrame(() => {
      this.frame = 0;
      turn.write(written);
      this.view.show(run, written);
      this.follow.step();
    });
  }
}
