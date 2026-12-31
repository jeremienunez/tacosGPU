// Public API and worker ownership. index.d.mts describes the module.
// worker.mjs owns the local file import, WASM instance and streaming ABI.
// `setting` names the setting that a refusal is about, when it is about one.
export class BonsaiError extends Error {
  constructor(code, setting) {
    super(code);
    this.name = "BonsaiError";
    this.code = code;
    if (setting) this.setting = setting;
  }
}

function checkSignal(signal) {
  if (signal != null && !(signal instanceof AbortSignal)) throw new TypeError("expected an AbortSignal");
  if (signal?.aborted) throw new BonsaiError("Cancelled");
}

// One record per message: role byte, byte length on 32 bits, UTF-8 text.
const roles = ["system", "user", "assistant"];
function records(messages) {
  const encoder = new TextEncoder();
  const parts = messages.map((message) => {
    const role = roles.indexOf(message?.role);
    if (role < 0 || typeof message.text !== "string" || message.text.length > 65536) {
      throw new BonsaiError("InvalidPrompt");
    }
    const text = encoder.encode(message.text);
    const part = new Uint8Array(5 + text.length);
    part[0] = role;
    new DataView(part.buffer).setUint32(1, text.length, true);
    part.set(text, 5);
    return part;
  });
  const size = parts.reduce((sum, part) => sum + part.length, 0);
  if (!size || size > 65536) throw new BonsaiError("InvalidPrompt");
  const bytes = new Uint8Array(size);
  let offset = 0;
  for (const part of parts) {
    bytes.set(part, offset);
    offset += part.length;
  }
  return bytes;
}

// `context` is chosen here, once: the default of the engine when it is not given, else any
// length from 1 to the one that the file declares. The engine holds the bound, not this page.
export async function loadBonsai(file, { backend = "auto", context, gpuBudgetBytes, precision = "int8", signal } = {}) {
  checkSignal(signal);
  if (!(file instanceof Blob) || file.size !== 248302272) throw new BonsaiError("InvalidModel");
  if (context !== undefined && (!Number.isInteger(context) || context < 1 || context > 0xffffffff)) {
    throw new BonsaiError("InvalidContext", "context");
  }
  if (backend === "webgpu") {
    if (!["int8","f32"].includes(precision)) throw new BonsaiError("InvalidPrecision");
    if (!Number.isInteger(gpuBudgetBytes) || gpuBudgetBytes < 1 || gpuBudgetBytes > 0xffffffff) {
      throw new BonsaiError("InvalidBudget");
    }
  } else if (backend !== "auto" && backend !== "scalar") throw new BonsaiError("BackendUnavailable");
  let worker;
  try {
    worker = new Worker(new URL("./worker.mjs", import.meta.url), { type: "module" });
  } catch {
    throw new BonsaiError("BackendUnavailable");
  }
  let pending;
  let closed = false;

  function finish(value, error, setting) {
    const current = pending;
    if (!current) return;
    pending = undefined;
    current.signal?.removeEventListener("abort", cancel);
    if (error) current.reject(new BonsaiError(error, setting));
    else current.resolve(value);
  }

  function close(error, setting) {
    if (closed) return;
    closed = true;
    worker.terminate();
    finish(null, error, setting);
  }
  function cancel() {
    close("Cancelled");
  }

  worker.onerror = worker.onmessageerror = () => close("BackendUnavailable");
  worker.onmessage = ({ data }) => {
    if (closed || !pending) return;
    switch (data.type) {
      case "ready":
        finish(data);
        break;
      case "prefill":
        try {
          pending.onPrefill?.(data.tokens);
        } catch {
          close("ConsumerError");
        }
        break;
      case "token":
        pending.text += data.text;
        pending.count++;
        try {
          pending.onToken?.({ id: data.id, text: data.text });
        } catch {
          close("ConsumerError");
        }
        break;
      case "done":
        finish({ text: pending.text + data.tail, tokens: pending.count, stop: data.stop,
          ...(data.gpu && { gpu: data.gpu }) });
        break;
      case "error":
        if (data.code === "InvalidPrompt") finish(null, data.code);
        else close(data.code, data.setting);
        break;
      default:
        close("GenerationFailed");
    }
  };

  function send(message, signal, onToken, onPrefill) {
    return new Promise((resolve, reject) => {
      pending = { resolve, reject, signal, onToken, onPrefill, text: "", count: 0 };
      signal?.addEventListener("abort", cancel, { once: true });
      try {
        worker.postMessage(message, message.input ? [message.input.buffer] : []);
      } catch {
        close("BackendUnavailable");
      }
    });
  }

  const selected = await send({ type: "load", file, backend, context, gpuBudgetBytes, precision }, signal);
  return {
    backend: selected.backend,
    context: selected.context,
    ...(selected.fallback && { fallback: selected.fallback }),
    // Without `maxNewTokens` the engine applies its default quota. The context is the only bound:
    // a quota that leaves no place to a prompt is refused here, the exact sum by the engine.
    async generate(prompt, { maxNewTokens, signal, onToken, onPrefill } = {}) {
      if (closed) throw new BonsaiError("Disposed");
      if (pending) throw new BonsaiError("Busy");
      checkSignal(signal);
      const chat = Array.isArray(prompt);
      if (!chat && (typeof prompt !== "string" || !prompt.length || prompt.length > 65536) ||
          maxNewTokens !== undefined &&
          (!Number.isInteger(maxNewTokens) || maxNewTokens < 1 || maxNewTokens >= selected.context)) {
        throw new BonsaiError("InvalidPrompt");
      }
      const input = chat ? records(prompt) : new TextEncoder().encode(prompt);
      if (input.length > 65536) throw new BonsaiError("InvalidPrompt");
      return send({ type: "generate", input, chat, limit: maxNewTokens }, signal, onToken, onPrefill);
    },
    dispose() {
      close("Disposed");
    },
  };
}
