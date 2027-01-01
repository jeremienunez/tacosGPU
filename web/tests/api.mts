import { BonsaiError, loadBonsai, type Generation, type Setting } from "../index.mjs";

// The file gives the context, and the generation goes to the end of the text or of it.
async function example(file: File, signal: AbortSignal): Promise<Generation> {
  const model = await loadBonsai(file, { backend: "auto", signal });
  const cpu: "scalar" | "simd" = model.backend;
  const context: number = model.context;
  try {
    return await model.generate("Hello", {
      onToken(token) { token.text.toUpperCase(); },
      onPrefill(count) { count.toFixed(); },
      signal,
    });
  } finally {
    model.dispose();
  }
}

// Every setting given, on each way to compute.
void loadBonsai(new Blob(), { backend: "scalar", context: 1024 });
void loadBonsai(new Blob(), { backend: "webgpu", gpuBudgetBytes: 360846312, precision: "int8", context: 512 });
void loadBonsai(new Blob(), { backend: "webgpu", gpuBudgetBytes: 360846312, precision: "f32" });
// @ts-expect-error Remote paths cannot stand in for local files.
void loadBonsai("model.gguf", { backend: "auto" });
// @ts-expect-error A context is a number of tokens.
void loadBonsai(new Blob(), { backend: "auto", context: "512" });
// The module writes no default for what the file does not say.
// @ts-expect-error The way to compute is given by the caller.
void loadBonsai(new Blob());
// @ts-expect-error The way to compute is given by the caller.
void loadBonsai(new Blob(), { context: 1024 });
// @ts-expect-error A WebGPU request needs an explicit device budget.
void loadBonsai(new Blob(), { backend: "webgpu", precision: "int8", context: 512 });
// @ts-expect-error A WebGPU request needs an explicit precision.
void loadBonsai(new Blob(), { backend: "webgpu", gpuBudgetBytes: 360846312, context: 512 });

async function quota(file: File): Promise<void> {
  const model = await loadBonsai(file, { backend: "auto", context: 1024 });
  const made = await model.generate("Hello");
  await model.generate("Hello", { maxNewTokens: 8 });
  // @ts-expect-error A quota is a number of tokens.
  await model.generate("Hello", { maxNewTokens: "8" });
  const end: "eos" | "limit" | "context" = made.stop;
  const refused: Setting | undefined = new BonsaiError("InvalidPrompt", "maxNewTokens").setting;
  void [end, refused];
}
void quota;
void example;
