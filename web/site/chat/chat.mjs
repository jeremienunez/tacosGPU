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
// - asking.mjs: one question, from the field to its answer, or back to the field.
// - writing.mjs: an answer on its way. turn.mjs: one exchange on screen.
// - pals.mjs: n and u, the two signs that move while the model works.
// - markdown.mjs: its lists and bold. weaves.mjs: its last bytes in signs.
// - troubles.mjs: failures in words.
import { ask } from "./asking.mjs";
import { Dialogue } from "./dialogue.mjs";
import { Engine } from "./engine.mjs";
import { bind, gates, rest, tell } from "./controls.mjs";
import { lift } from "./turn.mjs";
import { forget, kept, obtain } from "./model.mjs";
import { arm } from "../machine.mjs";
import { models, size as weight } from "../models.mjs";
import { say } from "./troubles.mjs";

const get = (id) => document.getElementById(id);
export class Chat {
  constructor(view, full, reasoning) {
    Object.assign(this, { view, full, reasoning, dialogue: new Dialogue(), engine: null, stop: null, path: "simd", model: models[0] });
    full.onchange = () => this.place();
    full.onfit = () => this.turn?.reveal();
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
    // A download under way is for the model left behind.
    this.stop?.abort();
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
    return this.engine?.can ?? { context: this.model.context, think: this.model.think };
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

  // The browser may hold the file of the model from an earlier visit.
  async look() {
    const model = this.model;
    const held = await kept(model);
    // Another model was chosen meanwhile: its own look writes the button.
    if (model !== this.model) return;
    this.kept = held;
    get("get").textContent = held ? "Open the saved model" : `Load ${model.name}, ${weight(model.bytes)}`;
    get("forget").hidden = !held;
    this.reasoning.look(this.can());
    tell(this);
  }

  async fetch() {
    const model = this.model;
    const stop = (this.stop = new AbortController());
    this.trouble();
    this.state("loading", "Downloading");
    this.view.progress(0, 0, model);
    try {
      const file = await obtain(model, (mib, share, piece) => {
        this.view.progress(share, mib, model, piece);
        get("status").textContent = `Hugging Face, prism-ml: ${mib} of ${weight(model.bytes)}`;
      }, stop.signal);
      await this.look();
      // Another model was chosen meanwhile: this file is not its own.
      if (model !== this.model) return;
      // Bytes that the engine refuses are not the file of the model: they are not kept.
      if ((await this.open(file)) === "InvalidModel") {
        await forget(model);
        await this.look();
      }
    } catch {
      this.state("empty");
      this.view.rest();
      if (!stop.signal.aborted) this.trouble(say({ code: "Unavailable" }, this.model));
    }
  }

  // A file from the disk is the model that has its weight, and the menu takes it. One that the
  // menu closes here is not read: its reason says why. A file of another weight is none of the
  // models: the engine answers for it, and no model is named.
  local(file) {
    const own = models.find(({ bytes }) => bytes === file.size);
    if (!own) return this.open(file, null);
    const why = this.picker.closed(own);
    if (why) return this.trouble(`${own.name} does not open here: ${why}.`);
    if (own !== this.model) this.picker.show(own);
    return this.open(file);
  }

  // `named` is the model that a refusal speaks of: none for a file that is none of them.
  async open(file, named = this.model) {
    this.stop = null;
    this.engine?.close();
    this.trouble();
    this.state("opening", "Checking the SHA-256 and starting the engine");
    this.view.check(file);
    const engine = (this.engine = new Engine(file, this.model, { path: this.path, arm: arm(this.picker?.found) }));
    try {
      await engine.open();
      // Another model was chosen while it read: what it opened is nobody's.
      if (engine !== this.engine) return engine.close();
      this.view.engine(engine);
      this.view.show({ offsets: [] });
      this.view.load("done");
      this.reasoning.look(this.can());
      this.state("ready");
      rest(this.full.on);
    } catch (error) {
      if (engine !== this.engine) return;
      this.engine = null;
      this.state("empty");
      this.view.rest();
      this.trouble(say(error, named));
      return error.code;
    }
  }

  // `draft` is what stays in the field.
  send(text, draft) {
    return ask(this, text, draft);
  }
}
