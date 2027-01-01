// Public API and worker ownership. index.d.mts describes the module.
// worker.mjs owns the local file import, WASM instance and streaming ABI.
// `setting` names the setting that a refusal is about, when it is about one, and `says` is the
// reason in the words of the engine, with its figures. `account` is what held for the request.
export class BonsaiError extends Error {
  constructor(code, { setting, says, account } = {}) {
    super(code);
    this.name = "BonsaiError";
    this.code = code;
    if (setting) this.setting = setting;
    if (says) this.says = says;
    if (account) this.account = account;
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

const count = (value) => Number.isInteger(value) && value > 0;
// These refusals leave the model open: the request alone has no answer.
const open = ["InvalidPrompt", "Cancelled"];

// The module writes no default. What the file says is asked of nobody: without `context`, it is
// the length that the file declares, and the engine holds that bound, not this page. What the
// file does not say, the way to compute, the format of the keys and values and the plan of a card,
// is given here or refused by its name: `settings` goes to the engine as it is.
export async function loadBonsai(file, { backend, context, settings, signal } = {}) {
  checkSignal(signal);
  if (!(file instanceof Blob)) throw new BonsaiError("InvalidModel");
  if (!["auto", "scalar", "webgpu"].includes(backend)) throw new BonsaiError("BackendUnavailable", { setting: "backend" });
  if (context !== undefined && !count(context)) throw new BonsaiError("InvalidContext", { setting: "context" });
  // The context has its own option, whatever computes: among the settings it would be lost in silence.
  if (settings?.context !== undefined) throw new BonsaiError("InvalidSetting", { setting: "context" });
  let worker;
  try {
    worker = new Worker(new URL("./worker.mjs", import.meta.url), { type: "module" });
  } catch {
    throw new BonsaiError("BackendUnavailable");
  }
  let pending;
  let closed = false;
  let selected;

  function finish(value, error, why) {
    const current = pending;
    if (!current) return;
    pending = undefined;
    current.signal?.removeEventListener("abort", cancel);
    if (error) current.reject(new BonsaiError(error, why));
    else current.resolve(value);
  }

  function close(error, why) {
    if (closed) return;
    closed = true;
    worker.terminate();
    finish(null, error, why);
  }
  // A module that waits for a card hears the page, and stops there: the model stays open. One
  // that computes by itself hears nothing before it ends, and its worker ends instead. What was
  // already on its way is nobody's: a request that was given up gives no token and no answer.
  function cancel() {
    if (selected?.backend !== "webgpu") return close("Cancelled");
    pending.cancelled = true;
    worker.postMessage({ type: "cancel" });
  }

  worker.onerror = worker.onmessageerror = () => close("BackendUnavailable");
  worker.onmessage = ({ data }) => {
    if (closed || !pending) return;
    if (pending.cancelled && data.type !== "error") {
      if (data.type === "done") finish(null, "Cancelled", data);
      return;
    }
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
          account: data.account });
        break;
      case "error":
        if (open.includes(data.code)) finish(null, data.code, data);
        else close(data.code, data);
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

  selected = await send({ type: "load", file, backend, context, settings }, signal);
  return {
    backend: selected.backend,
    context: selected.context,
    ...(selected.fallback && { fallback: selected.fallback }),
    get closed() {
      return closed;
    },
    // Without `maxNewTokens` the generation goes to the end of the text or of the context. A
    // quota larger than the room is no fault: `stop` says which end came first.
    async generate(prompt, { maxNewTokens, signal, onToken, onPrefill } = {}) {
      if (closed) throw new BonsaiError("Disposed");
      if (pending) throw new BonsaiError("Busy");
      checkSignal(signal);
      const kind = Array.isArray(prompt) ? "chat" : typeof prompt === "string" ? "text" : "ids";
      if (kind === "ids" && !(prompt instanceof Uint32Array)) throw invalid();
      if (maxNewTokens !== undefined && !count(maxNewTokens)) throw new BonsaiError("InvalidPrompt", { setting: "maxNewTokens" });
      const input = kind === "chat" ? records(prompt, selected.room)
        : encoded([kind === "ids" ? prompt.join() : prompt], 0, selected.room).bytes;
      return send({ type: "generate", input, kind, limit: maxNewTokens }, signal, onToken, onPrefill);
    },
    dispose() {
      close("Disposed");
    },
  };
}
