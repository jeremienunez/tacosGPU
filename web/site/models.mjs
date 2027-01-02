// The models of the menu, and the one that Auto takes.
//
// `engine` names what runs the model on this page, and `cpu` says that it needs no graphics
// card. `computer` closes a model on a phone. The figures come from
// files.mjs, which the build writes from the records of the files: none is written here.
import { files } from "./files.mjs";
import { MIB } from "./machine.mjs";

const KIB = 1024;
const GIB = 1024 * MIB;
export const AUTO = "auto";
// From the smallest file to the largest.
export const models = [
  { id: "1.7b", name: "Bonsai 1.7B", engine: "tacosgpu", cpu: true },
  { id: "2b", name: "Bonsai 2 2B", engine: "tacosgpu" },
  { id: "4b", name: "Bonsai 2 4B", engine: "tacosgpu" },
  { id: "9b", name: "Bonsai 2 9B", engine: "tacosgpu" },
  { id: "27b", name: "Bonsai 2.5 27B", engine: "tacosgpu", computer: true },
].map((model) => ({ ...model, ...files[model.id] }));

export const size = (bytes) =>
  bytes < MIB ? `${Math.round(bytes / KIB)} KiB` : bytes < GIB ? `${Math.round(bytes / MIB)} MiB` : `${(bytes / GIB).toFixed(1)} GiB`;

// Can this page open the model on this device? "no": it is not for this kind of device, or a
// limit that the page can read refuses it. "unknown": the limits pass, but no browser tells how much graphics
// memory is free, so only the engine can tell. A phone has the same limits as a computer, and its
// visitor reads that nobody checked the model there.
export function fit(model, { gpu, suspends, mobile }) {
  const no = (why) => ({ fits: "no", why });
  if (model.computer && mobile) return no("on a computer with a graphics card only");
  if (model.cpu) return { fits: "yes", why: "runs here, on every path" };
  if (!gpu) return no("needs a graphics card, through WebGPU");
  if (gpu.software) return no("needs a graphics card, this one is emulated");
  if (!suspends) return no("needs a browser with JSPI, such as Chrome");
  if (gpu.binding < model.binding) return no(`needs a ${size(model.binding)} buffer, this GPU allows ${size(gpu.binding)}`);
  const room = size(model.fixed);
  return { fits: "unknown", why: mobile ? `not checked on a phone yet, opens if it has ${room} free` : `opens if the card has ${room} free` };
}

// Auto promises nothing that it cannot know: it takes the model that needs no graphics card.
// The others are a click away.
export const pick = (list = models) => ({ model: list.find(({ cpu }) => cpu), why: "opens on every device" });
