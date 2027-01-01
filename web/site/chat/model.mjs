// The model file: from the browser's own storage, from its publisher, or from
// the disk. The worker checks its SHA-256 before use, whatever the source.
import { files } from "../files.mjs";
import { MIB } from "../machine.mjs";

export const SIZE = files["1.7b"].bytes;
export const ADDRESS =
  "https://huggingface.co/prism-ml/Bonsai-1.7B-gguf/resolve/210a9e99f79cb184909d49595906526eb2b3dd9a/Bonsai-1.7B-Q1_0.gguf";
const STORE = "tacosgpu-model";

async function store() {
  try {
    return await globalThis.caches?.open(STORE);
  } catch {
    // Private windows can refuse storage. The page works without it.
    return undefined;
  }
}

export async function kept() {
  return Boolean(await (await store())?.match(ADDRESS));
}

export async function saved() {
  const answer = await (await store())?.match(ADDRESS);
  const file = await answer?.blob();
  return file?.size === SIZE ? file : null;
}

export async function forget() {
  await globalThis.caches?.delete(STORE);
}

// The file in memory. `onProgress` gets the size so far and the last bytes.
export async function download(onProgress, signal) {
  const answer = await fetch(ADDRESS, { signal, credentials: "omit", referrerPolicy: "no-referrer" });
  if (!answer.ok || !answer.body) throw new Error("Unavailable");
  const reader = answer.body.getReader();
  const parts = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    size += value.length;
    if (size > SIZE) {
      await reader.cancel();
      throw new Error("Unavailable");
    }
    parts.push(value);
    onProgress(size, value);
  }
  if (size !== SIZE) throw new Error("Unavailable");
  const file = new Blob(parts, { type: "application/octet-stream" });
  try {
    await (await store())?.put(ADDRESS, new Response(file));
  } catch {
    // Not enough room to keep it: this visit still has the file.
  }
  return file;
}

// The kept file, or a download that tells each new MiB of it.
export async function obtain(onStep, signal) {
  const file = await saved();
  if (file) return file;
  let shown = 0;
  return download((size, piece) => {
    const mib = Math.floor(size / MIB);
    if (mib === shown) return;
    shown = mib;
    onStep(mib, size / SIZE, piece);
  }, signal);
}
