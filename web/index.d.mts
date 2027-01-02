export type FailureCode = "InvalidModel" | "InvalidPrompt" | "InvalidSetting" | "InvalidContext" |
  "ModelCut" | "ModelTooLarge" | "InsufficientMemory" | "GenerationFailed" | "BackendUnavailable" |
  "NoJSPI" | "SoftwareCard" | "DeviceLimits" | "DeviceLost" | "GPUError" | "Cancelled" | "Busy" |
  "Disposed" | "ConsumerError";

/** How a key or a value of the context is kept: as a float of 32 bits or of 16, or in pages. */
export type KvFormat = "f32" | "f16" | "h4" | "h2";

/** What the processor of the module reads beside the context. It keeps 32 bits alone. */
export interface ProcessorSettings {
  "kv-format": Extract<KvFormat, "f32">;
}

/**
 * The choices of a plan on a graphics card, by the names of the engine. What the engine needs and
 * nobody gives is refused by its name.
 */
export interface CardSettings {
  /** What a table receives: the values as they are, or on 8 bits with one scale for a group. */
  activation?: "float" | "int8";
  /** The values that share a scale under `int8`. */
  "activation-group"?: number;
  /** How a key or a value is kept, and where. */
  "kv-format"?: KvFormat;
  "kv-home"?: string;
  /** Where the blocks are computed: one word for all of them, or one for each, with commas. */
  placement?: string;
  /** The most tokens of one submission, and the lanes that share one row of a table. */
  steps?: number;
  lanes?: number;
  /**
   * The most tokens of the prompt that are read together. Without it, each goes alone. No
   * submission holds more than `steps`: a larger batch is brought to it. A batch that holds more
   * than one token is refused by the name `batch` for the 1.7B model, and in a browser whose shader
   * language has no `packed_4x8_integer_dot_product`.
   */
  batch?: number;
  /** The most bytes of all the buffers together. Without it, the card alone is the limit. */
  "gpu-budget-bytes"?: number;
  separate?: boolean;
  timed?: boolean;
}

/** The settings that a refusal names. */
export type Setting = "backend" | "context" | "maxNewTokens" | "think" | keyof CardSettings;

/** What held for one request, whatever its end. It holds neither the prompt nor the file. */
export interface Account {
  /** Each setting of the engine, who gave it, and its value in the words of the engine. */
  settings: { name: string; origin: "given" | "file" | "context" | "absent"; value: string | null }[];
  /** Where each block of the model is computed, in their order. */
  blocks: ("card" | "processor")[];
  /**
   * On a graphics card: the bytes of its buffers once the request ended, what they would be for
   * the whole context, and what this request asked of it. `batch` is the batch that held, and
   * `batchHeldBy` the setting that brought it under the one of `settings`, or null.
   */
  card?: { bytes: number; whole: number; batch: number; batchHeldBy: "steps" | null; tokens: number; chosen: number; calls: number; batches: number; submissions: number; readBack: number };
  /**
   * On a processor: the bytes of memory that the module holds, its weights included. It grows with
   * the longest text, and never shrinks.
   */
  memory?: number;
}

export class BonsaiError extends Error {
  readonly code: FailureCode;
  /** The setting that the refusal is about, when it is about one. */
  readonly setting?: Setting;
  /** The reason in the words of the engine, with its figures. */
  readonly says?: string;
  /** What held for the request, when a model was open. */
  readonly account?: Account;
  constructor(code: FailureCode, why?: { setting?: Setting; says?: string; account?: Account });
}

export interface GenerationOptions {
  /**
   * New tokens at most. Without it, the generation goes to the end of the text or of the
   * context. A quota larger than the room is no fault: `stop` says which end came first.
   */
  maxNewTokens?: number;
  signal?: AbortSignal;
  /**
   * Whether the model thinks before it answers a conversation. Without it, the chat template of
   * the file decides: the models that can think do. Asked of a model that cannot, or given with
   * a prompt that is no conversation, it is refused with `InvalidPrompt`, and the refusal names it.
   */
  think?: boolean;
  onPrefill?: (promptTokens: number) => void;
  /**
   * Each token, with the whole characters that it ends: none while a character waits for its
   * end, and none for the marker that ends the thinking. `part` says what they belong to.
   */
  onToken?: (token: { id: number; text: string; part: "thinking" | "answer" }) => void;
}

/** One turn. Markers typed in a text stay ordinary text. */
export type Message = { role: "system" | "user"; text: string } | {
  role: "assistant";
  text: string;
  /**
   * What the model thought before this answer, as `Generation` gives it: empty when it did not.
   * The chat template keeps it or leaves it out.
   */
  thinking?: string;
};

export interface Generation {
  /** The answer alone: empty when the end came while the model was thinking. */
  text: string;
  /** What the model thought before it. Empty when it did not. */
  thinking: string;
  /** The tokens of both. */
  tokens: number;
  /**
   * The end of the text, the quota, a card or a module without memory for more, or the end of
   * the context: the one that came first.
   */
  stop: "eos" | "limit" | "memory" | "context";
  account: Account;
}

export interface Bonsai {
  readonly backend: "scalar" | "simd" | "webgpu";
  /** The context that was given, or the length that the model file declares. */
  readonly context: number;
  /** Whether the chat template of the file lets the model think before it answers. */
  readonly thinks: boolean;
  /**
   * Why the processor computes when a graphics card was asked for: this browser has none for the
   * engine. It never stands in for a card that refuses the model.
   */
  readonly fallback?: "NoJSPI" | "SoftwareCard" | "BackendUnavailable";
  /** Whether the model is gone: after a failure, and after `dispose`. */
  readonly closed: boolean;
  /**
   * Continue a text or the numbers of its tokens, or answer a conversation whose last message is
   * not from the assistant. A prompt longer than the context is refused with `InvalidPrompt`, and
   * one that the context holds but the memory has no places for with `InsufficientMemory`: both
   * leave the model open.
   * On a graphics card, a request that is aborted leaves the model open for the next one.
   */
  generate(prompt: string | Uint32Array | readonly Message[], options?: GenerationOptions): Promise<Generation>;
  dispose(): void;
}

/**
 * The module writes no default. `backend` says how to compute, which no file says: without it
 * the creation is refused with `BackendUnavailable`. `context` is given once, here, from 1 to
 * the length that the model file declares; without it, it is that length. A context outside
 * the file is refused with `InvalidContext`, one that the card or its budget does not hold with
 * `InsufficientMemory`. A refusal names its setting, and no smaller context is taken. On a
 * processor a text takes its memory as it goes on, and `stop` says when there is no more.
 * The processor serves the 1.7B file alone. It reads `kv-format` among the settings, and refuses
 * by its name any other setting, or another format than `f32`.
 */
export function loadBonsai(
  file: Blob,
  options: { backend: "auto" | "scalar"; settings: ProcessorSettings; context?: number; signal?: AbortSignal }
): Promise<Bonsai & { readonly backend: "scalar" | "simd" }>;

/**
 * The WebGPU variant serves every published file, with the plan that `settings` and the file give
 * for this card. What the card does not hold is refused before anything is created there, with the
 * two figures in `says`: neither the processor nor a smaller context stands in.
 */
export function loadBonsai(
  file: Blob,
  options: { backend: "webgpu"; settings: CardSettings; context?: number; signal?: AbortSignal }
): Promise<Bonsai>;
