// A model file that changes on the disk while the module reads it towards a graphics card, in
// desktop Chrome. Run by hand, never by a hosted workflow: it computes. chrome.mjs says what it
// reads from the environment. SCRATCH is the directory where a copy of the file is made, and
// changed: 248 MB, taken away at the end. Not for the root user, whom no file refuses.
import assert from "node:assert/strict";
import { appendFile, chmod, copyFile, mkdtemp, rm, stat, truncate, utimes } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DENSE, open, passed, PLAN, until } from "./chrome.mjs";

const context = 512;
// In the worker, before the build: at its hundredth piece the engine waits for the server, which
// changes the file. A refusal is told only once the browser has said what became of the card.
function watch() {
  const HALFWAY = 100, PATIENCE = 2000;
  let pieces = 0, bytes = 0, lost;
  const read = FileReaderSync.prototype.readAsArrayBuffer;
  FileReaderSync.prototype.readAsArrayBuffer = function (piece) {
    if (++pieces === HALFWAY) {
      const ask = new XMLHttpRequest();
      ask.open("GET", "/halfway", false);
      ask.send();
    }
    return read.call(this, piece);
  };
  const create = GPUDevice.prototype.createBuffer;
  GPUDevice.prototype.createBuffer = function (wanted) {
    lost = this.lost;
    bytes += wanted.size;
    return create.call(this, wanted);
  };
  const post = self.postMessage.bind(self);
  self.postMessage = async (data) => {
    if (data.type === "error") {
      const kept = new Promise((later) => setTimeout(later, PATIENCE, "kept"));
      const card = await Promise.race([lost?.then(({ reason }) => reason), kept]);
      new BroadcastChannel("card").postMessage({ pieces, bytes, card });
    }
    post(data);
  };
}

const directory = await mkdtemp(join(process.env.SCRATCH ?? tmpdir(), "changed-"));
const copy = join(directory, "model.gguf");
const { size } = await stat(DENSE);
// As a file that was there before: whoever reads it knows a change by its date.
async function restore() {
  await rm(copy, { force: true });
  await copyFile(DENSE, copy);
  await utimes(copy, new Date(0), new Date(0));
}
const changes = {
  shorter: () => truncate(copy, size - 1),
  "cut before the next piece": () => truncate(copy, 1),
  longer: () => appendFile(copy, "x"),
  unreadable: () => chmod(copy, 0),
  gone: () => rm(copy),
};
let change, changed = 0;
const { browser, page, requests, close } = await open({ first: watch, asked: {
  "/halfway": async () => { changed++; await change?.(); },
} });
try {
  console.log("Chrome", browser.version());
  const load = async () => {
    await page.setInputFiles("input", copy);
    return page.evaluate(async ([settings, context]) => {
      const channel = new BroadcastChannel("card");
      const card = new Promise((heard) => { channel.onmessage = ({ data }) => heard(data); });
      const file = document.querySelector("input").files[0];
      const model = await api.loadBonsai(file, { backend: "webgpu", settings, context }).catch((e) => e);
      if (model instanceof api.BonsaiError) return { code: model.code, says: model.says, ...await card };
      const { text, account } = await model.generate("The sky is blue", { maxNewTokens: 1 });
      model.dispose();
      return { backend: model.backend, text, onCard: account.card.chosen };
    }, [PLAN, context]);
  };
  const gone = () => until(() => page.workers().length === 0, "the end of the worker");

  await restore();
  const good = await load();
  await gone();
  assert.deepEqual([good.backend, good.onCard], ["webgpu", 1]);
  for (const [name, act] of Object.entries(changes)) {
    change = act;
    const { code, says, pieces, bytes, card } = await load();
    console.log(name + ":", code, "(" + says + ") at piece", pieces, "with", bytes, "bytes asked of the card, then", card);
    assert.deepEqual([code, says], ["ModelCut", "the file ended, or changed, while it was read"]);
    // The card had taken the whole model by then. The browser says that the module gave it back,
    // and the worker that held it is gone.
    assert.ok(bytes > size);
    assert.equal(card, "destroyed");
    await gone();
    change = undefined;
    await restore();
    assert.deepEqual(await load(), good);
    await gone();
  }
  assert.equal(changed, 1 + 2 * Object.keys(changes).length);
  assert.equal(requests.filter((path) => path === "/").length, 1);
  passed("bdd_w48_file_changes");
} finally {
  await close();
  await rm(directory, { recursive: true });
}
