// The file of a model: from the browser's own storage, from its publisher, or from
// the disk. The worker checks its SHA-256 before use, whatever the source. Each model
// keeps its own file, at its pinned address.
import { files } from "../files.mjs";
import { MIB } from "../machine.mjs";

// The weight of the first model, which the sentences of troubles.mjs name.
export const SIZE = files["1.7b"].bytes;
const STORE = "tacosgpu-model";

async function store() {
  try {
    return await globalThis.caches?.open(STORE);
  } catch {
    // Private windows can refuse storage. The page works without it.
    return undefined;
  }
}

// The storage of the browser, unless it says that it has no room for so many bytes.
async function room(bytes) {
  const { quota, usage } = (await globalThis.navigator?.storage?.estimate?.()) ?? {};
  return quota - usage < bytes ? undefined : store();
}

export async function kept(model) {
  return Boolean(await (await store())?.match(model.address));
}

export async function saved(model) {
  const answer = await (await store())?.match(model.address);
  const file = await answer?.blob();
  return file?.size === model.bytes ? file : null;
}

export async function forget(model) {
  await (await store())?.delete(model.address);
}

// What the publisher sends, counted as it comes: a file of more or fewer bytes than the model
// is refused. `failed` tells a download that broke from a browser that would not keep it.
async function fetched(model, onProgress, signal) {
  const answer = await fetch(model.address, { signal, credentials: "omit", referrerPolicy: "no-referrer" });
  if (!answer.ok || !answer.body) throw new Error("Unavailable");
  const reader = answer.body.getReader();
  const from = { failed: false };
  let size = 0;
  from.stream = new ReadableStream({
    async pull(out) {
      try {
        const { done, value } = await reader.read();
        size += value?.length ?? 0;
        if (size > model.bytes || (done && size < model.bytes)) throw new Error("Unavailable");
        if (done) return out.close();
        onProgress(size, value);
        out.enqueue(value);
      } catch (error) {
        from.failed = true;
        reader.cancel().catch(() => {});
        out.error(error);
      }
    },
    cancel: (reason) => reader.cancel(reason),
  });
  return from;
}

// The file, written into the browser's storage as it comes. In memory only when the browser
// will not keep it. What is incomplete, too long or stopped is not kept.
export async function download(model, onProgress, signal) {
  const cache = await room(model.bytes);
  if (cache) {
    const from = await fetched(model, onProgress, signal);
    try {
      await cache.put(model.address, new Response(from.stream));
      return await (await cache.match(model.address)).blob();
    } catch (error) {
      await cache.delete(model.address);
      if (from.failed || signal?.aborted) throw error;
    }
  }
  return new Response((await fetched(model, onProgress, signal)).stream).blob();
}

// The kept file, or a download that tells each new MiB of it.
export async function obtain(model, onStep, signal) {
  const file = await saved(model);
  if (file) return file;
  let shown = 0;
  return download(model, (size, piece) => {
    const mib = Math.floor(size / MIB);
    if (mib === shown) return;
    shown = mib;
    onStep(mib, size / model.bytes, piece);
  }, signal);
}
