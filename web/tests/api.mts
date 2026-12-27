import { loadBonsai, type Generation } from "../index.mjs";

async function example(file: File, signal: AbortSignal): Promise<Generation> {
  const model = await loadBonsai(file, { signal });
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
void loadBonsai(new Blob(), { backend: "webgpu", gpuBudgetBytes: 243099464 });
// @ts-expect-error A WebGPU request needs an explicit device budget.
void loadBonsai(new Blob(), { backend: "webgpu" });
