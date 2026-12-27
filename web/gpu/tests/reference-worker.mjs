// Validation only. Import the external, caller-built, pinned engine locally.
import { createEngine } from "./bitgpu.mjs";
let engine;
self.onmessage = async ({ data }) => {
  try {
    if (data.type === "load") {
      const adapter = await navigator.gpu.requestAdapter({ powerPreference: "high-performance" });
      const { vendor, architecture, isFallbackAdapter } = adapter.info;
      const manifest = await (await fetch("/manifest.json")).json();
      const aux = await (await fetch("/aux.bin")).arrayBuffer();
      engine = await createEngine({
        manifest,
        aux,
        dataUrl: "local.gguf",
        fetchStream: async () => data.file.stream(),
        maxSeqLen: 512,
        activation: data.opts.activation,
        kvCache: "f32",
      });
      postMessage({ type: "ready", cap: engine.capabilities, adapter: [vendor, architecture, isFallbackAdapter] });
    } else if (data.type === "run") {
      const result = await engine.generate(data.ids, {
        maxTokens: 128,
        temperature: 0,
        stopTokens: [151645],
        reuseCache: false,
        reusePrefix: false,
        onToken: (id) => postMessage({ type: "id", id }),
      });
      postMessage({ type: "done", result, cap: engine.capabilities });
    } else if (data.type === "close") {
      engine.dispose();
      postMessage({ type: "closed" });
    }
  } catch (e) {
    postMessage({ type: "error", message: e.message, stack: e.stack });
  }
};
