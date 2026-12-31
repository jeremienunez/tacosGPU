import { loadBonsai, type Generation } from "../index.mjs";

async function example(file: File, signal: AbortSignal): Promise<Generation> {
  const model = await loadBonsai(file, { signal, context: 1024 });
  const cpu: "scalar" | "simd" = model.backend;
  const context: number = model.context;
  try {
    return await model.generate("Hello", {
      onToken(token) { token.text.toUpperCase(); },
      onPrefill(count) { count.toFixed(); },
      signal,
      maxNewTokens: 1,
    });
  } finally {
    model.dispose();
  }
}

// @ts-expect-error Remote paths cannot stand in for local files.
void loadBonsai("model.gguf");
void loadBonsai(new Blob(), { backend: "webgpu", gpuBudgetBytes: 360846312, precision: "int8" });
// @ts-expect-error A WebGPU request needs an explicit device budget.
void loadBonsai(new Blob(), { backend: "webgpu" });
void loadBonsai(new Blob(), { backend: "webgpu", gpuBudgetBytes: 360846312, context: 512 });
// @ts-expect-error A context is a number of tokens.
void loadBonsai(new Blob(), { context: "512" });
