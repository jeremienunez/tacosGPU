export type FailureCode = "InvalidModel" | "InvalidPrompt" | "InsufficientMemory" |
  "GenerationFailed" | "BackendUnavailable" | "Cancelled" | "Busy" | "Disposed" |
  "ConsumerError" | "GPUError" | "DeviceLost" | "InvalidBudget" | "InvalidPrecision" |
  "InvalidContext" | "UnsupportedContext" | "ModelCut" |
  "ModelTooLarge";

/** The settings that a refusal names. */
export type Setting = "backend" | "context" | "precision" | "gpuBudgetBytes" | "maxNewTokens";

export class BonsaiError extends Error {
  readonly code: FailureCode;
  /** The setting that the refusal is about, when it is about one. */
  readonly setting?: Setting;
  constructor(code: FailureCode, setting?: Setting);
}

export interface GenerationOptions {
  /**
   * New tokens at most. Without it, the generation goes to the end of the text or of the
   * context. A quota larger than the room is no fault: `stop` says which end came first.
   */
  maxNewTokens?: number;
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
  /** The end of the text, the quota, or the end of the context: the one that came first. */
  stop: "eos" | "limit" | "context";
}

export interface Bonsai {
  readonly backend: "scalar" | "simd" | "webgpu";
  /** The context that was given, or the length that the model file declares. */
  readonly context: number;
  readonly fallback?: "NoJSPI" | "InsufficientMemory" | "DeviceLimits" |
    "DeviceLost" | "GPUError" | "BackendUnavailable";
  /**
   * Continue a text, or answer a conversation whose last message is not from the assistant.
   * Only a prompt longer than the context is refused, with `InvalidPrompt`.
   */
  generate(prompt: string | readonly Message[], options?: GenerationOptions): Promise<Generation>;
  dispose(): void;
}

/**
 * The module writes no default. `backend` says how to compute, which no file says: without it
 * the creation is refused with `BackendUnavailable`. `context` is given once, here, from 1 to
 * the length that the model file declares; without it, it is that length. A context outside
 * the file is refused with `InvalidContext`, one that the memory of the module does not hold
 * with `InsufficientMemory`. A refusal names its setting, and no smaller context is taken.
 */
export function loadBonsai(
  file: Blob,
  options: { backend: "auto" | "scalar"; context?: number; signal?: AbortSignal }
): Promise<Bonsai & { readonly backend: "scalar" | "simd" }>;

/**
 * The WebGPU variant also asks for its precision and for the bytes that the device may take.
 * It holds the context of its kernels, 512: any other, given or declared by the file, is
 * refused with `UnsupportedContext`, and neither the processor nor another context stands in.
 */
export function loadBonsai(
  file: Blob,
  options: { backend: "webgpu"; precision: "int8" | "f32"; gpuBudgetBytes: number;
    context?: number; signal?: AbortSignal }
): Promise<Bonsai>;
