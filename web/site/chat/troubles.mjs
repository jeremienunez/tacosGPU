// What went wrong, in words, and what to do next.
import { SIZE } from "./model.mjs";

export const troubles = {
  InvalidModel: `This is not the expected file. Bonsai-1.7B-Q1_0.gguf weighs ${SIZE.toLocaleString("en")} bytes.`,
  ModelCut: "The file changed while it was read. Open it again.",
  ModelTooLarge: "This file is too large for the engine in a browser.",
  InvalidPrompt: "This message is too long. The question and its answer share one window of tokens.",
  Unsupported: "This engine cannot answer that way. Choose another reasoning mode.",
  InsufficientMemory: "There is not enough memory for the model on this device.",
  DeviceLost: "The graphics card stopped answering. Send your message again to restart it.",
  GPUError: "The graphics card reported an error. Send your message again to restart it.",
  BackendUnavailable: "The engine could not start in this browser.",
  Unavailable: "The model could not be downloaded from here. Download it from Hugging Face, then open the file from the Model menu.",
};
export const say = (error) => troubles[error.code ?? error.message] ?? "The answer stopped on an error. Send your message again.";
