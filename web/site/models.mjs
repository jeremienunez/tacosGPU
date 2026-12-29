// The models of the menu, and the one that Auto picks for a device.
//
// Bytes and largest tables come from research/scaling: `plan` is weights and
// state at 512 slots, `binding` the largest table that one GPU buffer must hold.
// `engine` names what runs the model on this page. null: nothing here runs it.
import { MIB } from "./machine.mjs";

const GIB = 1024 * MIB;
export const AUTO = "auto";
export const models = [
  { id: "1.7b", name: "Bonsai 1.7B", bytes: 248302272, plan: 360846312, binding: 43680672, engine: "tacosgpu", cpu: true },
  { id: "4b", name: "Bonsai 2 4B", bytes: 949549920, plan: 1165.14 * MIB, binding: 158924800, engine: null },
  { id: "9b", name: "Bonsai 2 9B", bytes: 1997486976, plan: 2376.67 * MIB, binding: 254279680, engine: null },
  { id: "27b", name: "Bonsai 2.5 27B", bytes: 5993834848, plan: 7120.47 * MIB, binding: 317849600, engine: null },
];

export const size = (bytes) =>
  bytes < GIB ? `${Math.round(bytes / MIB)} MiB` : `${(bytes / GIB).toFixed(1)} GiB`;

// Can this device open the model? "no": a limit that the page can read refuses
// it. "unknown": the limits pass, but no browser tells how much graphics memory
// is free, so only a load can tell. Auto never picks an unknown.
const SHARE = 4;
export function fit(model, { gpu, memory }) {
  if (!model.engine) return { fits: "no", why: "not in this engine yet" };
  if (model.cpu) return { fits: "yes", why: "runs on every path" };
  if (!gpu) return { fits: "no", why: "needs WebGPU" };
  if (gpu.software) return { fits: "no", why: "the adapter is emulated" };
  if (gpu.binding < model.binding)
    return { fits: "no", why: `needs a ${size(model.binding)} buffer, this GPU allows ${size(gpu.binding)}` };
  // The weights and state may take a quarter of the memory that is reported.
  if (memory !== null && model.plan <= (memory * GIB) / SHARE) return { fits: "yes", why: `fits ${memory} GiB of memory` };
  return { fits: "unknown", why: "memory unknown until it loads" };
}

// The largest model that surely fits. A phone or a metered line keeps the
// smallest: no phone run of the others is recorded, and their files are large.
export function pick(device, list = models) {
  const [smallest] = list;
  if (device.saveData) return { model: smallest, why: "data saver is on" };
  if (device.mobile) return { model: smallest, why: "the only one measured on a phone" };
  const model = list.findLast((item) => fit(item, device).fits === "yes") ?? smallest;
  const waiting = model === smallest && list.some((item) => !item.engine);
  return { model, why: waiting ? "the larger ones are not in this engine yet" : fit(model, device).why };
}
