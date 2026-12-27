import { loadBonsai, type Generation } from "../index.mjs";

async function example(file: File, signal: AbortSignal): Promise<Generation> {
  const model = await loadBonsai(file, { signal });
  const cpu: "scalar" | "simd" = model.backend;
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
