// What went wrong, in words, and what to do next.
export const troubles = {
  InvalidModel: "This is not the expected file. Bonsai-1.7B-Q1_0.gguf weighs 248,302,272 bytes.",
  InvalidPrompt: "This message is too long. The question and its answer share 512 tokens.",
  InsufficientMemory: "There is not enough memory for the model on this device.",
  DeviceLost: "The graphics card stopped answering. Send your message again to restart it.",
  GPUError: "The graphics card reported an error. Send your message again to restart it.",
  BackendUnavailable: "The engine could not start in this browser.",
  Unavailable: "The model could not be downloaded from here. Download it from Hugging Face, then choose the file.",
};
export const say = (error) => troubles[error.code ?? error.message] ?? "The answer stopped on an error. Send your message again.";
