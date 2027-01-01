import { BonsaiError, loadBonsai, type CardSettings, type Generation, type ProcessorSettings,
  type Setting } from "../index.mjs";

const exact: ProcessorSettings = { "kv-format": "f32" };

// The file gives the context, and the generation goes to the end of the text or of it.
async function example(file: File, signal: AbortSignal): Promise<Generation> {
  const model = await loadBonsai(file, { backend: "auto", settings: exact, signal });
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
void loadBonsai(new Blob(), { backend: "scalar", settings: exact, context: 1024 });
const plan: CardSettings = { activation: "int8", "activation-group": 32, "kv-format": "f32",
  "kv-home": "card", placement: "card", steps: 16, lanes: 4, separate: false, timed: false };
void loadBonsai(new Blob(), { backend: "webgpu", settings: { ...plan, "gpu-budget-bytes": 360846312 }, context: 512 });
// Without a budget, the card alone is the limit.
void loadBonsai(new Blob(), { backend: "webgpu", settings: plan });
// @ts-expect-error Remote paths cannot stand in for local files.
void loadBonsai("model.gguf", { backend: "auto", settings: exact });
// @ts-expect-error A context is a number of tokens.
void loadBonsai(new Blob(), { backend: "auto", settings: exact, context: "512" });
// The module writes no default for what the file does not say.
// @ts-expect-error The way to compute is given by the caller.
void loadBonsai(new Blob());
// @ts-expect-error The way to compute is given by the caller.
void loadBonsai(new Blob(), { context: 1024 });
// @ts-expect-error The processor needs the format of the keys and values.
void loadBonsai(new Blob(), { backend: "auto", context: 512 });
// @ts-expect-error The processor keeps 32 bits alone.
void loadBonsai(new Blob(), { backend: "auto", settings: { "kv-format": "f16" } });
// @ts-expect-error A format is one of the two that the engine has.
void loadBonsai(new Blob(), { backend: "webgpu", settings: { ...plan, "kv-format": "m4" } });
// @ts-expect-error A card follows a plan, which nobody writes in the place of the caller.
void loadBonsai(new Blob(), { backend: "webgpu", context: 512 });
// @ts-expect-error An activation is one of the two that the engine has.
void loadBonsai(new Blob(), { backend: "webgpu", settings: { ...plan, activation: "int4" } });
// @ts-expect-error A budget is a number of bytes, under the name of the engine.
void loadBonsai(new Blob(), { backend: "webgpu", settings: { ...plan, gpuBudgetBytes: 360846312 } });

async function quota(file: File): Promise<void> {
  const model = await loadBonsai(file, { backend: "auto", settings: exact, context: 1024 });
  const made = await model.generate("Hello");
  await model.generate("Hello", { maxNewTokens: 8 });
  // @ts-expect-error A quota is a number of tokens.
  await model.generate("Hello", { maxNewTokens: "8" });
  const end: "eos" | "limit" | "context" = made.stop;
  const refused: Setting | undefined = new BonsaiError("InvalidPrompt", { setting: "maxNewTokens" }).setting;
  const bytes: number | undefined = made.account.card?.bytes;
  const says: string | undefined = new BonsaiError("DeviceLimits", { says: "context: 8193" }).says;
  void [end, refused, bytes, says];
}
void quota;
void example;
