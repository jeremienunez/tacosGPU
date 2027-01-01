// Requests one after the other on one model of a real graphics card, in desktop Chrome: nothing of
// a request is left in the next one. Run by hand, never by a hosted workflow: it computes.
// chrome.mjs says what it reads from the environment.
// The module gives tokens and no score. The scores are read on the card instead, behind the back
// of the engine: after each submission that chooses tokens, the row that its last token was chosen
// from is copied and hashed. With one token for each submission, that is the row of every token.
// The 1.7B holds the recorded tokens, and the hybrid 2B a state that each token changes.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { workload } from "../gpu/tests/workload.mjs";
import { DENSE, hybrid, open, passed, PLAN } from "./chrome.mjs";

const [context, quota] = [512, 16];
const { prompt } = workload();
const fixture = new URL("../../fixtures/bonsai-1.7b/reference_outputs.tsv", import.meta.url);
const recorded = (await readFile(fixture, "utf8")).split("\n")
  .find((row) => row.startsWith("added\teven-numbers\t")).split("\t")[4].split(" ").map(Number);

// In the worker, before the build.
function watch() {
  let device, scores;
  self.rows = [];
  const bind = GPUDevice.prototype.createBindGroup;
  GPUDevice.prototype.createBindGroup = function (given) {
    // The kernel that compares the scores reads them at its second place.
    if (given.layout.label === "shortlist") {
      device = this;
      scores = given.entries.find(({ binding }) => binding === 1).resource;
    }
    return bind.call(this, given);
  };
  const map = GPUBuffer.prototype.mapAsync;
  // The engine asks for its tokens right after their submission: the copy comes next on the card.
  GPUBuffer.prototype.mapAsync = function (...given) {
    const { buffer, offset, size } = scores;
    const copy = device.createBuffer({ size, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ });
    const commands = device.createCommandEncoder();
    commands.copyBufferToBuffer(buffer, offset, copy, 0, size);
    device.queue.submit([commands.finish()]);
    self.rows.push(map.call(copy, GPUMapMode.READ).then(async () => {
      const digest = await crypto.subtle.digest("SHA-256", copy.getMappedRange());
      copy.destroy();
      return Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, "0")).join("");
    }));
    return map.apply(this, given);
  };
}

const { browser, page, close } = await open({ first: watch });
try {
  console.log("Chrome", browser.version());
  for (const [name, file, steps] of [["1.7B", DENSE, 1], ["1.7B", DENSE, PLAN.steps],
    ["2B", hybrid(), 1], ["2B", hybrid(), PLAN.steps]]) {
    await page.setInputFiles("input", file);
    assert.equal(await page.evaluate(async ([settings, context]) => {
      const file = document.querySelector("input").files[0];
      window.engine = await api.loadBonsai(file, { backend: "webgpu", settings, context });
      return engine.backend;
    }, [{ ...PLAN, steps }, context]), "webgpu");
    const [worker] = page.workers();
    // One request, whole: its tokens, how it ended, and the scores that the card had.
    // `during` is asked at its first token: another request, or its own end.
    async function play(text, maxNewTokens, during) {
      await worker.evaluate(() => { self.rows = []; });
      const seen = await page.evaluate(async ([text, maxNewTokens, during]) => {
        const ids = [], controller = new AbortController();
        let other;
        const end = await engine.generate(text, { maxNewTokens, signal: controller.signal, onToken({ id }) {
          ids.push(id);
          if (ids.length > 1) return;
          if (during === "stop") controller.abort();
          if (during === "another") other = engine.generate("Another", { maxNewTokens: 1 }).then(() => "answered", (e) => e.code);
        } }).then(({ stop }) => stop, (e) => e.code);
        return { ids, end, other: await other };
      }, [text, maxNewTokens, during]);
      return { ...seen, scores: await worker.evaluate(() => Promise.all(self.rows)) };
    }

    const alone = await play(prompt, quota);
    assert.deepEqual([alone.end, alone.ids.length], ["limit", quota]);
    if (file === DENSE) assert.deepEqual(alone.ids.slice(0, recorded.length), recorded);
    // Each row is another one: what is compared is not a buffer that nobody writes.
    assert.ok(steps > 1 || alone.scores.length === quota);
    assert.equal(new Set(alone.scores).size, alone.scores.length);

    const longer = workload("384").prompt;
    const before = [
      ["a longer one", () => play(longer, 4 * quota), "limit"],
      ["a shorter one", () => play("Blue", 1), "limit"],
      ["a cancelled one", () => play(longer, 4 * quota, "stop"), "Cancelled"],
      ["a refused one", () => play(" a".repeat(context + 1), quota), "InvalidPrompt"],
    ];
    for (const [other, act, end] of before) {
      const ended = await act();
      assert.equal(ended.end, end, other);
      assert.deepEqual(await play(prompt, quota), alone, name + " after " + other);
    }
    const { other, ...same } = await play(prompt, quota, "another");
    assert.equal(other, "Busy");
    assert.deepEqual({ ...same, other: undefined }, alone, name + " while another one is asked");
    console.log(name, "by", steps, "tokens:", alone.ids.join(" ") + ",", alone.scores.length,
      "rows of scores, the same six times");
    await page.evaluate(() => engine.dispose());
  }
  passed("bdd_w55_requests_in_turn");
} finally {
  await close();
}
