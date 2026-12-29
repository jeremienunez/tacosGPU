// What this browser and this device offer, and the path to ask the engine for.
// The engine has the last word: it checks its own limits, falls back by itself
// and reports the path that it opened.
export const names = {
  webgpu: "WebGPU",
  simd: "WASM SIMD",
  scalar: "WASM scalar",
};
export const MIB = 1048576;

// Files and largest tables of research/scaling. Only the first one runs in
// this build. `binding` is the largest table that one GPU buffer must hold.
export const models = [
  { name: "Bonsai 1.7B", mib: 236.8, plan: 344.1, binding: 43_680_672, runs: true },
  { name: "Bonsai 2 4B", mib: 905.6, plan: 1165.1, binding: 158_924_800, runs: false },
  { name: "Bonsai 2 9B", mib: 1905, plan: 2376.7, binding: 254_279_680, runs: false },
  { name: "Bonsai 2.5 27B", mib: 5716.2, plan: 7120.5, binding: 317_849_600, runs: false },
];

async function graphics(gpu) {
  try {
    const adapter = await gpu?.requestAdapter({ powerPreference: "high-performance" });
    if (!adapter) return null;
    const info = adapter.info ?? {};
    const words = [info.vendor, info.architecture].filter(Boolean).join(" ");
    return {
      name: info.description || words || "Graphics card",
      software: Boolean(info.isFallbackAdapter ?? adapter.isFallbackAdapter),
      binding: Math.min(adapter.limits.maxBufferSize, adapter.limits.maxStorageBufferBindingSize),
    };
  } catch {
    return null;
  }
}

// The vector module of the engine itself, rather than a probe of our own.
async function vectorModule() {
  try {
    const answer = await fetch(new URL("./engine/simd.wasm", import.meta.url), { credentials: "omit" });
    return await answer.arrayBuffer();
  } catch {
    return new ArrayBuffer(0);
  }
}

export async function inspect(browser = navigator, wasm = WebAssembly, module = vectorModule) {
  return {
    gpu: await graphics(browser.gpu),
    suspends: Boolean(wasm.Suspending && wasm.promising),
    simd: wasm.validate(await module()),
    threads: browser.hardwareConcurrency ?? null,
  };
}

export function choose({ gpu, suspends, simd }) {
  const cpu = simd ? "simd" : "scalar";
  if (!gpu) return { path: cpu, why: "This browser gives no access to a graphics card." };
  if (gpu.software) return { path: cpu, why: "The graphics card is emulated here, so the processor is the better pick." };
  if (!suspends) return { path: cpu, why: "This browser cannot pause WebAssembly while the graphics card works." };
  return { path: "webgpu", why: "This browser can use the graphics card. The engine checks its limits before it starts." };
}

// What to say of each model on this device. No API tells how much graphics
// memory is free, so a large model is never promised.
export function verdict(model, { gpu, suspends }) {
  if (model.runs) return "Runs now";
  if (!gpu || gpu.software || !suspends) return "Not in this build. Will need a graphics card.";
  if (gpu.binding < model.binding) return "Not in this build. Too large a table for this card.";
  return "Not in this build. This card can hold its largest table.";
}
