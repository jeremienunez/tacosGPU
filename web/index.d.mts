export type FailureCode = "InvalidModel" | "InvalidPrompt" | "InsufficientMemory" |
  "GenerationFailed" | "BackendUnavailable" | "Cancelled" | "Busy" | "Disposed" |
  "ConsumerError" | "GPUError" | "DeviceLost" | "InvalidBudget" | "InvalidPrecision" |
  "InvalidContext" | "UnsupportedContext";

export class BonsaiError extends Error {
  readonly code: FailureCode;
  /** The setting that the refusal is about, when it is about one. */
  readonly setting?: "context" | "maxNewTokens";
  constructor(code: FailureCode, setting?: "context" | "maxNewTokens");
}

export interface GenerationOptions {
  /**
   * New tokens at most, given with each request: the module writes no default. With the
   * prompt it must fit the context, its only bound.
   */
  maxNewTokens: number;
  signal?: AbortSignal;
  onPrefill?: (promptTokens: number) => void;
  onToken?: (token: { id: number; text: string }) => void;
}

/** One turn. Markers typed in a text stay ordinary text. */
export interface Message {
  role: "system" | "user" | "assistant";
  text: string;
}

export interface GpuReport {
  blocks: number;
  heads: number;
  dispatches: number;
  uploads: number;
  gpuBytes: number;
  tables: number;
  batch: number;
  submissions: number;
  readbacks: number;
  precision: "int8" | "f32";
}

export interface Generation {
  gpu?: GpuReport;
  text: string;
  tokens: number;
  stop: "eos" | "limit";
}

export interface Bonsai {
  readonly backend: "scalar" | "simd" | "webgpu";
  /** The context that the module was created with. */
  readonly context: number;
  readonly fallback?: "NoJSPI" | "InsufficientMemory" | "DeviceLimits" |
    "DeviceLost" | "GPUError" | "BackendUnavailable";
  /** Continue a text, or answer a conversation whose last message is not from the assistant. */
  generate(prompt: string | readonly Message[], options: GenerationOptions): Promise<Generation>;
  dispose(): void;
}

/**
 * `context` is given once, here: any length from 1 to the one that the model file declares.
 * The module writes no default. A missing context, or one outside the file, is refused with
 * `InvalidContext`; one that the memory of the module does not hold with `InsufficientMemory`.
 * Both name the setting, and no smaller context is taken instead.
 */
export function loadBonsai(
  file: Blob,
  options: { backend?: "auto" | "scalar"; context: number; signal?: AbortSignal }
): Promise<Bonsai & { readonly backend: "scalar" | "simd" }>;

/**
 * The WebGPU variant holds the context of its kernels, 512: any other is refused with
 * `UnsupportedContext`, and neither the processor nor another context stands in.
 */
export function loadBonsai(
  file: Blob,
  options: { backend: "webgpu"; gpuBudgetBytes: number; context: number;
    precision?: "int8" | "f32"; signal?: AbortSignal }
): Promise<Bonsai>;
