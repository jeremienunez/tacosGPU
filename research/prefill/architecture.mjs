// Build-time specialization of the two-pipeline INT8 lab graph.
import { specialize } from "./prompt.mjs";

// Embedded in the worker. Family labels cover more than one device.
// Positive identification of a hardware adapter is required.
export function shareByArchitecture(info) {
  return info?.isFallbackAdapter === false && (
    (info.vendor === "intel" && info.architecture === "xe-lpg") ||
    (info.vendor === "qualcomm" && info.architecture === "adreno-8xx")
  );
}

export function architecturePreparation(source) {
  source = specialize(source,
    'info?.vendor !== "intel" || info.architecture !== "xe-lpg" || info.isFallbackAdapter !== false',
    '!shareByArchitecture(info)');
  source = specialize(source,
    'mode: pipeline ? "adaptive" : "unavailable"',
    'mode: pipeline ? "architecture" : "unavailable"');
  return shareByArchitecture.toString() + "\n" + source;
}
