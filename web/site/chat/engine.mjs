// The engine as the page uses it: it opens on the path picked for the device,
// and opens again by itself after a stop, because a stop ends the worker.
import { loadBonsai } from "../engine/index.mjs";

// 384 MiB, and the 344.1 MiB that the engine plans for this model in INT8.
export const GPU_BUDGET = 402653184;
export const GPU_PLAN = 360846312;

export class Engine {
  constructor(file, path, load = loadBonsai) {
    Object.assign(this, { file, path, load, model: null, loadMs: null, gpuBytes: GPU_PLAN });
  }

  async open(signal) {
    if (this.model) return this.model;
    const start = performance.now();
    const options = this.path === "webgpu" ? { backend: "webgpu", gpuBudgetBytes: GPU_BUDGET }
      : { backend: this.path === "scalar" ? "scalar" : "auto" };
    this.model = await this.load(this.file, { ...options, signal });
    this.loadMs = performance.now() - start;
    // The engine may have fallen back: what follows describes the path it opened.
    this.backend = this.model.backend;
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
      if (error.code !== "InvalidPrompt") this.close();
      throw error;
    }
  }

  close() {
    this.model?.dispose();
    this.model = null;
  }

  // Bytes held for the model. On a graphics card: the plan, then the buffers that
  // the engine reports, under a budget. Otherwise the file and a cache of 224 KiB
  // for each of the 512 slots, in ordinary memory and with no budget.
  memory() {
    return this.backend === "webgpu" ? { bytes: this.gpuBytes, budget: GPU_BUDGET }
      : { bytes: this.file.size + 512 * 224 * 1024, budget: null };
  }
}
