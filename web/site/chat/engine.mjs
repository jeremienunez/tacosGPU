// The engine as the page uses it: it opens on the path picked for the device,
// and opens again by itself after a stop, because a stop ends the worker.
import { loadBonsai } from "../engine/index.mjs";

// 384 MiB. The plan of this model takes 344.1 MiB.
export const GPU_BUDGET = 402653184;

export class Engine {
  constructor(file, path, load = loadBonsai) {
    Object.assign(this, { file, path, load, model: null, loadMs: null, gpuBytes: null });
  }

  async open(signal) {
    if (this.model) return this.model;
    const start = performance.now();
    const options = this.path === "webgpu" ? { backend: "webgpu", gpuBudgetBytes: GPU_BUDGET }
      : { backend: this.path === "scalar" ? "scalar" : "auto" };
    this.model = await this.load(this.file, { ...options, signal });
    this.loadMs = performance.now() - start;
    return this.model;
  }

  async generate(prompt, options) {
    const model = await this.open(options.signal);
    options.onReady?.();
    try {
      const answer = await model.generate(prompt, options);
      this.gpuBytes = answer.gpu?.gpuBytes ?? null;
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

  // Bytes held for the model: measured buffers on a graphics card, otherwise
  // the file and a cache of 224 KiB for each of the 512 slots.
  memory() {
    return this.gpuBytes ?? this.file.size + 512 * 224 * 1024;
  }
}
