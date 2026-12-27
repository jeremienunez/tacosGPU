export type FailureCode = "InvalidModel" | "InvalidPrompt" | "InsufficientMemory" |
  "GenerationFailed" | "BackendUnavailable" | "Cancelled" | "Busy" | "Disposed" |
  "ConsumerError";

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

export interface Generation {
  text: string;
  tokens: number;
  stop: "eos" | "limit";
}

export interface Bonsai {
  readonly backend: "scalar" | "simd";
  generate(text: string, options?: GenerationOptions): Promise<Generation>;
  dispose(): void;
}

export function loadBonsai(
  file: Blob,
  options?: { backend?: "auto" | "scalar"; signal?: AbortSignal }
): Promise<Bonsai>;
