import { loadProjection, type ProjectionRequest } from "../index.mjs";

const req: ProjectionRequest = {
  weights: new Blob([new Uint8Array(18)]),
  input: new Float32Array(128),
  rows: 1,
  budgetBytes: 540,
};
const backend = await loadProjection(null);
const { output, gpuBytes } = await backend(req);
const size: number = gpuBytes;
const row: Float32Array = output;

// @ts-expect-error a byte budget is mandatory for each call
await backend({ weights: req.weights, input: row, rows: size });
