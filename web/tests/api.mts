import { BonsaiError, loadBonsai, type Generation } from "../index.mjs";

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
void loadBonsai("model.gguf", { context: 1024 });
void loadBonsai(new Blob(), { backend: "webgpu", gpuBudgetBytes: 360846312, precision: "int8", context: 512 });
// @ts-expect-error A WebGPU request needs an explicit device budget.
void loadBonsai(new Blob(), { backend: "webgpu", context: 512 });
// @ts-expect-error A context is a number of tokens.
void loadBonsai(new Blob(), { context: "512" });
// The module writes no default: the caller gives the context, on every backend.
// @ts-expect-error The context is given when the module is created.
void loadBonsai(new Blob());
// @ts-expect-error The context is given when the module is created.
void loadBonsai(new Blob(), { backend: "scalar" });
// @ts-expect-error The context is given when the module is created.
void loadBonsai(new Blob(), { backend: "webgpu", gpuBudgetBytes: 360846312 });

async function quota(file: File): Promise<void> {
  const model = await loadBonsai(file, { context: 1024 });
  // @ts-expect-error The quota of new tokens is given with each request.
  await model.generate("Hello");
  // @ts-expect-error The quota of new tokens is given with each request.
  await model.generate("Hello", { onToken() {} });
  const refused: "context" | "maxNewTokens" | undefined = new BonsaiError("InvalidPrompt", "maxNewTokens").setting;
  void refused;
}
void quota;
