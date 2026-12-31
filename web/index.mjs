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

const invalid = () => new BonsaiError("InvalidPrompt");

// The bytes of a request, in one buffer of at most `room` bytes: what the engine counted for
// its context. A text has at least one byte and at most three for each unit of its length: a
// request that cannot fit is refused before anything is allocated, encoded or sent.
function encoded(texts, header, room) {
  let least = 0, most = 0;
  for (const text of texts) {
    least += header + text.length;
    most += header + 3 * text.length;
    if (least > room) throw invalid();
  }
  if (!least) throw invalid();
  const bytes = new Uint8Array(Math.min(most, room));
  const encoder = new TextEncoder();
  let end = 0;
  const starts = texts.map((text) => {
    const start = end;
    end += header;
    if (end > bytes.length) throw invalid();
    const { read, written } = encoder.encodeInto(text, bytes.subarray(end));
    if (read < text.length) throw invalid();
    end += written;
    return start;
  });
  return { bytes: bytes.subarray(0, end), starts };
}

// One record per message: role byte, byte length on 32 bits, UTF-8 text. No bound of the
// bytes nor of the messages is written here: the engine knows what its context can hold.
const HEADER = 5;
const roles = ["system", "user", "assistant"];
function records(messages, room) {
  const kinds = messages.map((message) => {
    const role = roles.indexOf(message?.role);
    if (role < 0 || typeof message.text !== "string") throw invalid();
    return role;
  });
  const { bytes, starts } = encoded(messages.map((message) => message.text), HEADER, room);
  const view = new DataView(bytes.buffer);
  starts.forEach((start, index) => {
    bytes[start] = kinds[index];
    view.setUint32(start + 1, (starts[index + 1] ?? bytes.length) - start - HEADER, true);
  });
  return bytes;
}

// `context` is given here, once: any length from 1 to the one that the file declares. The
// module writes no default, and the engine holds the bound, not this page.
export async function loadBonsai(file, { backend = "auto", context, gpuBudgetBytes, precision = "int8", signal } = {}) {
  checkSignal(signal);
  if (!(file instanceof Blob) || file.size !== 248302272) throw new BonsaiError("InvalidModel");
  if (!Number.isInteger(context) || context < 1 || context > 0xffffffff) {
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
    // `maxNewTokens` is given with each request: the module writes no default quota. The
    // context is its only bound: a quota that leaves no place to a prompt is refused here by
    // the name of the setting, the exact sum by the engine.
    async generate(prompt, { maxNewTokens, signal, onToken, onPrefill } = {}) {
      if (closed) throw new BonsaiError("Disposed");
      if (pending) throw new BonsaiError("Busy");
      checkSignal(signal);
      const chat = Array.isArray(prompt);
      if (!chat && (typeof prompt !== "string" || !prompt.length)) throw new BonsaiError("InvalidPrompt");
      if (!Number.isInteger(maxNewTokens) || maxNewTokens < 1 || maxNewTokens >= selected.context) {
        throw new BonsaiError("InvalidPrompt", "maxNewTokens");
      }
      const input = chat ? records(prompt, selected.room) : encoded([prompt], 0, selected.room).bytes;
      return send({ type: "generate", input, chat, limit: maxNewTokens }, signal, onToken, onPrefill);
    },
    dispose() {
      close("Disposed");
    },
  };
}
