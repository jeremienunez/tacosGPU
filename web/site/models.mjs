// The models of the menu, and the one that Auto picks for a device.
//
// `engine` names what runs the model on this page. null: only the command line of the
// project runs it today. The figures come from files.mjs, which the build writes from
// the records of the files: none is written here.
import { files } from "./files.mjs";
import { MIB } from "./machine.mjs";

const KIB = 1024;
const GIB = 1024 * MIB;
export const AUTO = "auto";
// From the smallest file to the largest.
export const models = [
  { id: "1.7b", name: "Bonsai 1.7B", engine: "tacosgpu", cpu: true },
  { id: "2b", name: "Bonsai 2 2B", engine: null },
  { id: "4b", name: "Bonsai 2 4B", engine: null },
  { id: "9b", name: "Bonsai 2 9B", engine: null },
  { id: "27b", name: "Bonsai 2.5 27B", engine: null },
].map((model) => ({ ...model, ...files[model.id] }));

export const size = (bytes) =>
  bytes < MIB ? `${Math.round(bytes / KIB)} KiB` : bytes < GIB ? `${Math.round(bytes / MIB)} MiB` : `${(bytes / GIB).toFixed(1)} GiB`;

// Can this page open the model on this device? "no": nothing here runs it, or a limit that
// the page can read refuses it. "unknown": the limits pass, but no browser tells how much
// graphics memory is free, so only a load can tell. Auto never picks an unknown.
const SHARE = 4;
export function fit(model, { gpu, memory }) {
  if (!model.engine) return { fits: "no", why: "command line only, for now" };
  if (model.cpu) return { fits: "yes", why: "runs here, on every path" };
  if (!gpu) return { fits: "no", why: "needs WebGPU" };
  if (gpu.software) return { fits: "no", why: "the adapter is emulated" };
  if (gpu.binding < model.binding)
    return { fits: "no", why: `needs a ${size(model.binding)} buffer, this GPU allows ${size(gpu.binding)}` };
  // The weights and state may take a quarter of the memory that is reported.
  if (memory !== null && model.weights + model.state <= (memory * GIB) / SHARE) return { fits: "yes", why: `fits ${memory} GiB of memory` };
  return { fits: "unknown", why: "memory unknown until it loads" };
}

// The largest model that surely fits. A phone or a metered line keeps the smallest: the
// other files are large.
export function pick(device, list = models) {
  const [smallest, ...others] = list;
  if (!others.some((model) => model.engine)) return { model: smallest, why: "the only one that runs here for now" };
  if (device.saveData) return { model: smallest, why: "data saver is on" };
  if (device.mobile) return { model: smallest, why: "the smallest file, for a phone" };
  const model = list.findLast((item) => fit(item, device).fits === "yes") ?? smallest;
  return { model, why: fit(model, device).why };
}
