// What this browser and this device offer, and the path to ask the engine for.
// The engine has the last word: it checks its own limits, falls back by itself
// and reports the path that it opened.
export const names = {
  webgpu: "WebGPU",
  simd: "WASM SIMD",
  scalar: "WASM scalar",
};
export const MIB = 1048576;
// Who makes the graphics of phones and of ARM machines, by the names that WebGPU gives.
const ARM = new Set(["apple", "arm", "img-tec", "qualcomm", "samsung"]);

export async function graphics(gpu) {
  try {
    const adapter = await gpu?.requestAdapter({ powerPreference: "high-performance" });
    if (!adapter) return null;
    const info = adapter.info ?? {};
    const words = [info.vendor, info.architecture].filter(Boolean).join(" ");
    return {
      name: info.description || words || "Graphics card",
      vendor: info.vendor ?? "",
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
    mobile: browser.userAgentData?.mobile ?? /Mobi/.test(browser.userAgent ?? ""),
  };
}

// A phone, or a machine whose card comes with an ARM processor.
export const arm = (found) => Boolean(found?.mobile) || ARM.has(found?.gpu?.vendor);

// The choices of the visitor: Auto, or a path by name. `closed` is what the
// browser refuses for sure.
export function ways(found) {
  const auto = choose(found);
  const cpu = found.simd ? "simd" : "scalar";
  return [
    { id: "auto", name: "Auto", path: auto.path, why: `${names[auto.path]}. ${auto.why}` },
    { id: "webgpu", name: "WebGPU", path: "webgpu", closed: !(found.gpu && found.suspends), why: "The graphics card. When it cannot, Bonsai 1.7B runs on the processor." },
    { id: "cpu", name: "CPU", path: cpu, why: `${names[cpu]}, on one thread.` },
  ];
}

export function choose({ gpu, suspends, simd }) {
  const cpu = simd ? "simd" : "scalar";
  if (!gpu) return { path: cpu, why: "This browser gives no access to a graphics card." };
  if (gpu.software) return { path: cpu, why: "The graphics card is emulated here, so the processor is the better pick." };
  if (!suspends) return { path: cpu, why: "This browser cannot pause WebAssembly while the graphics card works." };
  return { path: "webgpu", why: "This browser can use the graphics card. The engine checks its limits before it starts." };
}
