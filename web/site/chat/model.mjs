// The file of a model: from the browser's own storage, from its publisher, or from
// the disk. The worker checks its SHA-256 before use, whatever the source. Each model
// keeps its own file, at its pinned address.
import { MIB } from "../machine.mjs";

const STORE = "tacosgpu-model";

async function store() {
  try {
    return await globalThis.caches?.open(STORE);
  } catch {
    // Private windows can refuse storage. The page works without it.
    return undefined;
  }
}

// What the storage holds for a model. A browser can keep a large file and refuse to open it
// again: it is then as good as absent, and a file just received still serves this visit.
export async function kept(model) {
  try {
    return Boolean(await (await store())?.match(model.address));
  } catch {
    return false;
  }
}

export async function saved(model) {
  try {
    const answer = await (await store())?.match(model.address);
    const file = await answer?.blob();
    return file?.size === model.bytes ? file : null;
  } catch {
    return null;
  }
}

export async function forget(model) {
  await (await store())?.delete(model.address);
}

// The bytes of a model's file, counted as they come: more or fewer than it has are refused.
function counted(bytes, onProgress) {
  let size = 0;
  return new TransformStream({
    transform(piece, out) {
      size += piece.length;
      if (size > bytes) throw new Error("Unavailable");
      onProgress(size, piece);
      out.enqueue(piece);
    },
    flush() {
      if (size !== bytes) throw new Error("Unavailable");
    },
  });
}

// The file from its publisher, whole, then kept when the browser takes it. One download:
// what is incomplete, too long or stopped is never written, a refusal to keep still leaves
// this visit the file, and what another tab wrote is not touched. The browser holds a large
// file on disk as it comes, not in the page.
export async function download(model, onProgress, signal) {
  const answer = await fetch(model.address, { signal, credentials: "omit", referrerPolicy: "no-referrer" });
  if (!answer.ok || !answer.body) throw new Error("Unavailable");
  const file = await new Response(answer.body.pipeThrough(counted(model.bytes, onProgress))).blob();
  try {
    await (await store())?.put(model.address, new Response(file));
  } catch {
    // Not enough room to keep it: this visit still has the file.
  }
  return file;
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
