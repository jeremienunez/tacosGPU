export type ProjectionFailure = "RuntimeUnavailable" | "InvalidShape" | "InvalidPayload" |
  "InvalidInput" | "InvalidProjection" | "InsufficientMemory" | "ReadFailed";
export class ProjectionError extends Error {
  code: ProjectionFailure;
  constructor(code: ProjectionFailure);
}
export interface ProjectionRequest {
  weights: Blob;
  input: Float32Array;
  rows: number;
  budgetBytes: number;
}
export interface ProjectionResult {
  output: Float32Array;
  backend: "webgpu" | "wasm";
  fallback?: "BackendUnavailable" | "ScalarRequired" | "DeviceLimits" | "DeviceLost" | "GPUError" |
    "NonFiniteOutput";
  tileRows: number;
  gpuBytes: number;
}
export type Projection = (request: ProjectionRequest) => Promise<ProjectionResult>;
/** Omit the argument for navigator.gpu, pass null to force the Rust reference. */
export function loadProjection(gpu?: null | {
  requestAdapter(options: { powerPreference: "high-performance" }): Promise<unknown>;
}): Promise<Projection>;
