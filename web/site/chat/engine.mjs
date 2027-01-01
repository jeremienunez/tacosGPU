// The engine as the page uses it: it opens on the path picked for the device,
// and opens again by itself after a stop that ended the worker.
import { loadBonsai } from "../engine/index.mjs";
import { files, plan } from "../files.mjs";

// The graphics memory that this page lets the engine take: a choice of the page, like the plan of
// the card. The engine writes none of them, and refuses by its name what it needs and nobody gives.
export const GPU_BUDGET = 402653184;
export const PLAN = { activation: "int8", "activation-group": 32, "kv-format": "f32", "kv-home": "card",
  placement: "card", steps: 8, lanes: 16, "gpu-budget-bytes": GPU_BUDGET };

// The context that this page asks for, until it opens the one that the file declares: the engine
// holds any that the file, the card and the budget allow. Nothing else of the page writes it. Once
// the engine is open, `can` has the context that it holds and whatever else it announces, like
// think: { budget: [least, most] }.
export const NOW = { context: 512 };

export class Engine {
  constructor(file, path, load = loadBonsai) {
    Object.assign(this, { file, path, load, model: null, loadMs: null, gpuBytes: plan, can: NOW });
  }

  async open(signal) {
    if (this.model) return this.model;
    const start = performance.now();
    const options = this.path === "webgpu" ? { backend: "webgpu", settings: PLAN }
      : { backend: this.path === "scalar" ? "scalar" : "auto", settings: { "kv-format": PLAN["kv-format"] } };
    this.model = await this.load(this.file, { ...options, context: NOW.context, signal });
    this.loadMs = performance.now() - start;
    // The engine may have fallen back: what follows describes the path it opened.
    this.backend = this.model.backend;
    this.can = { context: this.model.context, ...this.model.can };
    return this.model;
  }

  async generate(prompt, options) {
    const model = await this.open(options.signal);
    try {
      const answer = await model.generate(prompt, options);
      this.gpuBytes = answer.account?.card?.bytes ?? this.gpuBytes;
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

  // Bytes held for the model. On a graphics card: the plan, then the buffers that
  // the engine says it holds, under a budget. Otherwise the file and the cache of its
  // context, in ordinary memory and with no budget.
  memory() {
    return this.backend === "webgpu" ? { bytes: this.gpuBytes, budget: GPU_BUDGET }
      : { bytes: this.file.size + this.can.context * files["1.7b"].slot, budget: null };
  }
}
