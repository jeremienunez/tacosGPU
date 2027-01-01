// The engine as the page uses it: it opens on the path picked for the device,
// and opens again by itself after a stop, because a stop ends the worker.
import { loadBonsai } from "../engine/index.mjs";
import { files, plan } from "../files.mjs";
import { LIMIT } from "./dialogue.mjs";

// The graphics memory that this page lets the engine take. The engine asks for a bound.
export const GPU_BUDGET = 402653184;

// What this page asks of the engine, which writes no default of its own: the context given
// when it is created, and the quota given with each request. The kernels of a graphics card
// hold this context and no other, until they hold the one that the file declares. Nothing
// else of the page writes it. An engine that does more says so in `can`: maxNewTokens,
// and think: { budget: [least, most] }.
export const NOW = { context: 512, maxNewTokens: LIMIT };
// The worker is still open after these: the request alone was refused.
const REFUSED = ["InvalidPrompt", "Unsupported"];

export class Engine {
  constructor(file, path, load = loadBonsai) {
    Object.assign(this, { file, path, load, model: null, loadMs: null, gpuBytes: plan, can: NOW });
  }

  async open(signal) {
    if (this.model) return this.model;
    const start = performance.now();
    const options = this.path === "webgpu" ? { backend: "webgpu", gpuBudgetBytes: GPU_BUDGET }
      : { backend: this.path === "scalar" ? "scalar" : "auto" };
    this.model = await this.load(this.file, { ...options, context: NOW.context, signal });
    this.loadMs = performance.now() - start;
    // The engine may have fallen back: what follows describes the path it opened.
    this.backend = this.model.backend;
    this.can = { ...NOW, context: this.model.context, ...this.model.can };
    return this.model;
  }

  async generate(prompt, options) {
    const model = await this.open(options.signal);
    options.onReady?.();
    try {
      const answer = await model.generate(prompt, options);
      this.gpuBytes = answer.gpu?.gpuBytes ?? this.gpuBytes;
      return answer;
    } catch (error) {
      // Every other failure has closed the worker.
      if (!REFUSED.includes(error.code)) this.close();
      throw error;
    }
  }

  close() {
    this.model?.dispose();
    this.model = null;
  }

  // Bytes held for the model. On a graphics card: the plan, then the buffers that
  // the engine reports, under a budget. Otherwise the file and the cache of its
  // context, in ordinary memory and with no budget.
  memory() {
    return this.backend === "webgpu" ? { bytes: this.gpuBytes, budget: GPU_BUDGET }
      : { bytes: this.file.size + this.can.context * files["1.7b"].slot, budget: null };
  }
}
