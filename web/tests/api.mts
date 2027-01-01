import { BonsaiError, loadBonsai, type CardSettings, type Generation, type Setting } from "../index.mjs";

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
const plan: CardSettings = { activation: "int8", "activation-group": 32, "kv-format": "f32",
  "kv-home": "card", placement: "card", steps: 16, lanes: 4, separate: false, timed: false };
void loadBonsai(new Blob(), { backend: "webgpu", settings: { ...plan, "gpu-budget-bytes": 360846312 }, context: 512 });
// Without a budget, the card alone is the limit.
void loadBonsai(new Blob(), { backend: "webgpu", settings: plan });
// A page may ask that the tokens of a prompt be read together.
void loadBonsai(new Blob(), { backend: "webgpu", settings: { ...plan, batch: 8 }, context: 512 });
// @ts-expect-error Remote paths cannot stand in for local files.
void loadBonsai("model.gguf", { backend: "auto" });
// @ts-expect-error A context is a number of tokens.
void loadBonsai(new Blob(), { backend: "auto", context: "512" });
// The module writes no default for what the file does not say.
// @ts-expect-error The way to compute is given by the caller.
void loadBonsai(new Blob());
// @ts-expect-error The way to compute is given by the caller.
void loadBonsai(new Blob(), { context: 1024 });
// @ts-expect-error A card follows a plan, which nobody writes in the place of the caller.
void loadBonsai(new Blob(), { backend: "webgpu", context: 512 });
// @ts-expect-error An activation is one of the two that the engine has.
void loadBonsai(new Blob(), { backend: "webgpu", settings: { ...plan, activation: "int4" } });
// @ts-expect-error A budget is a number of bytes, under the name of the engine.
void loadBonsai(new Blob(), { backend: "webgpu", settings: { ...plan, gpuBudgetBytes: 360846312 } });

async function quota(file: File): Promise<void> {
  const model = await loadBonsai(file, { backend: "auto", context: 1024 });
  const made = await model.generate("Hello");
  await model.generate("Hello", { maxNewTokens: 8 });
  // @ts-expect-error A quota is a number of tokens.
  await model.generate("Hello", { maxNewTokens: "8" });
  const end: "eos" | "limit" | "context" = made.stop;
  const refused: Setting | undefined = new BonsaiError("InvalidPrompt", { setting: "maxNewTokens" }).setting;
  const bytes: number | undefined = made.account.card?.bytes;
  const batch: number | undefined = made.account.card?.batch;
  const heldBy: "steps" | null | undefined = made.account.card?.batchHeldBy;
  const says: string | undefined = new BonsaiError("DeviceLimits", { says: "context: 8193" }).says;
  void [end, refused, bytes, batch, heldBy, says];
}
void quota;
void example;
