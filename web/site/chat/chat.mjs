// The console: get the model, talk to it, stop it, start again.
//
// - chat.mjs: the states of the console. controls.mjs: its buttons and keys.
// - full.mjs: the chat over the whole screen, and the ways back to the site.
// - menus.mjs: the two menus. picker.mjs: which model, where. reasoning.mjs: how.
// - model.mjs: the model file, from its repository, the browser or the disk.
// - engine.mjs: the engine of web/index.mjs, opened again after a stop.
// - dialogue.mjs: the turns that fit the context, and the figures of an answer.
// - figures.mjs: these figures on screen. rings.mjs: three of them as gauges.
// - loader.mjs: the model on its way, sign by sign.
// - writing.mjs: an answer on its way. turn.mjs: one exchange on screen.
// - markdown.mjs: its lists and bold. weaves.mjs: its last bytes in signs.
// - troubles.mjs: failures in words.
import { Dialogue } from "./dialogue.mjs";
import { Engine, NOW } from "./engine.mjs";
import { bind, fill, gates, rest, tell } from "./controls.mjs";
import { Turn, lift } from "./turn.mjs";
import { kept, obtain } from "./model.mjs";
import { models, size as weight } from "../models.mjs";
import { say, troubles } from "./troubles.mjs";
import { Writing } from "./writing.mjs";

const get = (id) => document.getElementById(id);
export class Chat {
  constructor(view, full, reasoning) {
    Object.assign(this, { view, full, reasoning, dialogue: new Dialogue(), engine: null, stop: null, path: "simd", model: models[0] });
    full.onchange = () => this.place();
    bind(this);
    this.state("empty");
  }

  // CSS shows what `data-state` says.
  state(name, status) {
    get("console").dataset.state = name;
    get("status").textContent = status ?? { empty: "No model yet", ready: "Ready", busy: "Writing" }[name] ?? "";
    gates(name);
    tell(this, name);
  }

  // Someone has asked something: CSS shows the log and not the title.
  talk(on) {
    this.talked = on;
    get("console").dataset.talked = on ? "yes" : "";
    this.view.rings.fit();
  }

  place() {
    this.view.rings.fit();
    if (this.full.on) lift(get("log"));
  }

  trouble(message = "") {
    get("trouble").textContent = message;
  }

  // Another model from the menu. The conversation stays: the new one reads it
  // again with the next message, which is also what loads it.
  use(model) {
    if (model === this.model) return;
    this.model = model;
    this.engine?.close();
    this.engine = null;
    this.state("empty");
    this.look();
  }

  // Another path. The engine opens on it with the next message, from its file.
  route(path) {
    if (path === this.path) return;
    this.path = path;
    this.engine?.close();
    if (this.engine) this.engine.path = path;
  }

  can() {
    return this.engine?.can ?? { ...NOW, ...this.model.can };
  }

  reset() {
    this.engine?.close();
    this.engine = null;
    this.fresh();
    this.state("empty");
  }

  fresh() {
    this.dialogue = new Dialogue();
    this.view.used = 0;
    this.view.clear();
    get("log").replaceChildren();
    this.talk(false);
    this.trouble();
    tell(this);
  }

  // The browser may hold the file from an earlier visit.
  async look() {
    this.kept = await kept();
    get("get").textContent = this.kept ? "Open the saved model" : `Load ${this.model.name}, ${weight(this.model.bytes)}`;
    get("forget").hidden = !this.kept;
    this.reasoning.look(this.can());
    tell(this);
  }

  async fetch() {
    const stop = (this.stop = new AbortController());
    this.trouble();
    this.state("loading", "Downloading");
    this.view.progress(0, 0, this.model);
    try {
      const file = await obtain((mib, share, piece) => {
        this.view.progress(share, mib, this.model, piece);
        get("status").textContent = `Hugging Face, prism-ml: ${mib} of ${weight(this.model.bytes)}`;
      }, stop.signal);
      await this.look();
      await this.open(file);
    } catch {
      this.state("empty");
      this.view.rest();
      if (!stop.signal.aborted) this.trouble(troubles.Unavailable);
    }
  }

  async open(file) {
    this.stop = null;
    this.engine?.close();
    this.trouble();
    this.state("opening", "Checking the SHA-256 and starting the engine");
    this.view.check(file);
    const engine = (this.engine = new Engine(file, this.path));
    try {
      await engine.open();
      this.view.engine(engine);
      this.view.show({ offsets: [] });
      this.view.load("done");
      this.reasoning.look(this.can());
      this.state("ready");
      rest(this.full.on);
    } catch (error) {
      this.engine = null;
      this.state("empty");
      this.view.rest();
      this.trouble(say(error));
    }
  }

  // `draft` is what stays in the field.
  async send(text, draft = "") {
    if (!text) return;
    const state = () => get("console").dataset.state;
    if (!["empty", "ready"].includes(state())) return;
    fill(draft);
    this.full.open();
    this.talk(true);
    const turn = new Turn(text);
    this.place();
    if (state() === "empty") await this.fetch();
    if (state() !== "ready") return this.giveBack(turn, draft || text);
    this.trouble();
    this.view.attach(turn);
    turn.read();
    this.place();
    const stop = (this.stop = new AbortController());
    const order = this.reasoning.request(this.can());
    const writing = new Writing(turn, this.view, order, () => this.state("busy"));
    this.state("busy", this.engine.model ? "Reading" : "Restarting the engine");
    let refused;
    try {
      const done = await this.dialogue.ask(this.engine, text, {
        ...writing.hooks(),
        signal: stop.signal,
        onReady: () => {
          writing.restart();
          this.view.engine(this.engine);
        },
      }, order);
      turn.end(done.said.trim(), [done.stop === "limit" && `cut at ${this.can().maxNewTokens} tokens`,
        done.dropped > 0 && "the oldest messages were dropped to make room"]);
    } catch (error) {
      if (error.code === "Cancelled") turn.stop(writing.text);
      else {
        refused = true;
        this.view.clear();
        this.giveBack(turn, draft || text);
        this.trouble(say(error));
      }
    }
    writing.end(refused);
    this.view.engine(this.engine);
    this.state("ready");
    rest(this.full.on);
  }

  // Give the message back rather than lose it.
  giveBack(turn, text) {
    turn.remove();
    this.talk(get("log").childElementCount > 0);
    fill(text);
  }
}
