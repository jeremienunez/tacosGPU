// What went wrong, in words, and what to do next. The sentences name the model that the visitor
// chose. The engine's own reason follows them, with the setting that it names.
const weight = ({ bytes }) => `${bytes.toLocaleString("en")} bytes`;

const troubles = {
  InvalidModel: (model) =>
    `This is not the file that the page expects for ${model.name}. ${model.file ?? "The right one"} weighs ${weight(model)}.`,
  ModelCut: ({ name }) => `The file of ${name} changed while it was read. Open it again.`,
  ModelTooLarge: ({ name }) => `The file of ${name} is too large for the engine in a browser.`,
  InvalidPrompt: ({ name }, { setting }) => (setting === "think"
    ? `${name} does not think before it answers. Choose another reasoning mode.`
    : `This message is too long for ${name}. The question and its answer share one window of tokens.`),
  InvalidContext: ({ name }) => `The engine cannot hold this context for ${name}.`,
  InvalidSetting: ({ name }) => `The engine does not take a setting that this page gives for ${name}.`,
  InsufficientMemory: ({ name }) => `There is not enough memory for ${name} on this device.`,
  DeviceLimits: ({ name }) => `This graphics card offers less than ${name} asks of it.`,
  NoJSPI: ({ name }) =>
    `${name} needs the graphics card, which this browser cannot give the engine without JSPI. Try another browser.`,
  SoftwareCard: ({ name }) => `${name} needs a graphics card, and this browser only imitates one on the processor.`,
  BackendUnavailable: ({ name }, { setting }) => (setting === "backend"
    ? `${name} needs a graphics card, and this browser gives the engine none.`
    : "The engine could not start in this browser."),
  DeviceLost: () => "The graphics card stopped answering. Send your message again to restart it.",
  GPUError: () => "The graphics card reported an error. Send your message again to restart it.",
  Unavailable: (model) => `${model.name} could not be downloaded from here. Download ${model.file ?? "its file"}, ` +
    `${weight(model)}, from Hugging Face, then open it from the Model menu.`,
};
const failed = "The answer stopped on an error. Send your message again.";

// The engine's reason, in its words. The setting is said apart when the reason does not begin
// with it.
function reason({ says, setting }) {
  const about = setting && !says?.startsWith(`${setting}: `) ? setting : "";
  if (says) return `The engine says: ${says}${about && ` (setting: ${about})`}.`;
  return about && `Setting: ${about}.`;
}

// A file that is none of the models has no name: the engine's reason says the rest.
export function say(error, model) {
  const code = error.code ?? error.message;
  const sentence = !model ? "This file was refused." : Object.hasOwn(troubles, code) ? troubles[code](model, error) : failed;
  return [sentence, reason(error)].filter(Boolean).join(" ");
}
