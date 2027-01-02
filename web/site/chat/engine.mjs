// The engine as the page uses it: it opens on the path picked for the device, with the
// context that the file declares, and opens again by itself after a stop that ended the
// worker. The card alone limits what it takes: the page gives no budget of bytes.
import { loadBonsai } from "../engine/index.mjs";

// How this page has a graphics card compute: choices that the engine writes no default for,
// and refuses by their name. How the keys and values are kept goes with the file: records.mjs.
export const PLAN = { activation: "int8", "activation-group": 32, "kv-home": "card", placement: "card", steps: 8, lanes: 16 };

// How many lanes of the card share one row of a table: four for the 1.7B on a phone and on an ARM
// machine, where the OnePlus 15 was faster with four, and sixteen elsewhere, where an RTX 5070 Ti was
// slower with four: research/prefill/ADRENO.fr.md and ARCHITECTURE.fr.md. A hybrid keeps sixteen
// everywhere: the 9B was slower on that phone once it had four.
const FEW = { lanes: 4 };
const few = ({ state }, arm) => (arm && !state ? FEW : {});

// The prompt of a hybrid is read as many tokens at a time as a submission holds, where the shaders
// of the browser multiply packed bytes. The engine refuses it elsewhere, and for the 1.7B, whose
// file has no recurrent state.
const PACKED = "packed_4x8_integer_dot_product";
const together = ({ state }, language) => (state && language?.has(PACKED) ? { batch: PLAN.steps } : {});

export class Engine {
  // `record` is what files.mjs says of the model of `file`. Until the engine is open, what it
  // announces and what the card takes are those of the record. `language` is what the shaders of
  // the browser can do. `path` is the one picked for the device, and `arm` what machine.mjs says
  // of it.
  constructor(file, record, { path, arm = false }, load = loadBonsai, language = globalThis.navigator?.gpu?.wgslLanguageFeatures) {
    const can = { context: record.context, think: record.think };
    const card = { bytes: record.fixed, whole: record.whole };
    Object.assign(this, { file, record, path, arm, load, language, can, card, ram: file.size, model: null, loadMs: null });
  }

  async open(signal) {
    if (this.model) return this.model;
    const start = performance.now();
    const kept = { "kv-format": this.record.kv };
    const asked = this.path === "webgpu"
      ? { backend: "webgpu", settings: { ...PLAN, ...kept, ...few(this.record, this.arm), ...together(this.record, this.language) } }
      : { backend: this.path === "scalar" ? "scalar" : "auto", settings: kept };
    this.model = await this.load(this.file, { ...asked, context: this.record.context, signal });
    this.loadMs = performance.now() - start;
    // The engine may have fallen back: what follows describes the path it opened.
    this.backend = this.model.backend;
    this.can = { context: this.model.context, think: this.model.thinks };
    return this.model;
  }

  async generate(prompt, options) {
    const model = await this.open(options.signal);
    try {
      const answer = await model.generate(prompt, options);
      const { card: { bytes, whole } = this.card, memory = this.ram } = answer.account ?? {};
      Object.assign(this, { card: { bytes, whole }, ram: memory });
      return answer;
    } catch (error) {
      // The request alone may be refused: its engine is still there for the next one.
      if (model.closed) this.close();
      throw error;
    }
  }

  close() {
    this.model?.dispose();
    this.model = null;
  }

  // Bytes held for the model. On a graphics card: what the engine says that it took, beside
  // what the whole context would take, and before the first answer what the plan of the file
  // says. On a processor: the ordinary memory that the engine holds, and before the first answer
  // the file alone.
  memory() {
    return this.backend === "webgpu" ? this.card
      : { bytes: this.ram, whole: null };
  }
}
