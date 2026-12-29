export type FailureCode = "InvalidModel" | "InvalidPrompt" | "InsufficientMemory" |
  "GenerationFailed" | "BackendUnavailable" | "Cancelled" | "Busy" | "Disposed" |
  "ConsumerError" | "GPUError" | "DeviceLost" | "InvalidBudget" | "InvalidPrecision";

export class BonsaiError extends Error {
  readonly code: FailureCode;
  constructor(code: FailureCode);
}

export interface GenerationOptions {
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
  stop: "eos" | "limit";
}

export interface Bonsai {
  readonly backend: "scalar" | "simd" | "webgpu";
  readonly fallback?: "NoJSPI" | "InsufficientMemory" | "DeviceLimits" |
    "DeviceLost" | "GPUError" | "BackendUnavailable";
  /** Continue a text, or answer a conversation whose last message is not from the assistant. */
  generate(prompt: string | readonly Message[], options?: GenerationOptions): Promise<Generation>;
  dispose(): void;
}

export function loadBonsai(
  file: Blob,
  options?: { backend?: "auto" | "scalar"; signal?: AbortSignal }
): Promise<Bonsai & { readonly backend: "scalar" | "simd" }>;

export function loadBonsai(
  file: Blob,
  options: { backend: "webgpu"; gpuBudgetBytes: number; precision?: "int8" | "f32"; signal?: AbortSignal }
): Promise<Bonsai>;
