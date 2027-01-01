// A request that the page gives up while the graphics card still owes it an answer, in desktop
// Chrome. Run by hand, never by a hosted workflow: it computes. chrome.mjs says what it reads
// from the environment. The answers of the card are held back in the worker, so that each comes
// when the trial lets it: before the next request starts, or after.
import assert from "node:assert/strict";
import { workload } from "../gpu/tests/workload.mjs";
import { DENSE, open, passed, PLAN, until } from "./chrome.mjs";

const [context, quota] = [512, 24];
// When the late answers come, and how many tokens the request that is given up may have. With the
// first token and one submission, its last answer is the late one: it is given up all the same.
const cases = [["before", quota], ["before", 1 + PLAN.steps], ["after", quota]];
// The two texts have no token in common at the same place: one that changed hands would show.
const [given, next] = [workload().prompt, "The capital of France is"];

// In the worker, before the build. The first answer of a request has one token and comes at once.
function hold() {
  self.start = (held) => Object.assign(self, { asked: 0, held, late: [], cancelled: false });
  self.start(false);
  // Let the oldest answers go, `count` of them, and hold no other one.
  self.release = (count) => {
    self.held = false;
    for (const go of self.late.splice(0, count)) go();
    return self.late.length;
  };
  const map = GPUBuffer.prototype.mapAsync;
  GPUBuffer.prototype.mapAsync = function (...given) {
    const came = map.apply(this, given);
    if (!self.held || ++self.asked === 1) return came;
    return new Promise((go) => self.late.push(go)).then(() => came);
  };
  self.addEventListener("message", ({ data }) => { if (data.type === "cancel") self.cancelled = true; });
}

const { browser, page, close } = await open({ first: hold });
try {
  console.log("Chrome", browser.version());
  await page.setInputFiles("input", DENSE);
  await page.evaluate(async ([settings, context]) => {
    const file = document.querySelector("input").files[0];
    window.engine = await api.loadBonsai(file, { backend: "webgpu", settings, context });
    // A request under way: what the page was given so far, and how it ends.
    window.ask = (text, maxNewTokens) => {
      const controller = new AbortController(), ids = [];
      const request = { ids, read: 0, stop: () => controller.abort() };
      request.end = engine.generate(text, { maxNewTokens, signal: controller.signal,
        onPrefill: (tokens) => { request.read = tokens; }, onToken: ({ id }) => ids.push(id),
      }).then(({ stop }) => stop, (error) => error.code);
      return request;
    };
  }, [PLAN, context]);
  const [worker] = page.workers();
  const play = (text) => page.evaluate(async ([text, quota]) => {
    const { end, ids } = ask(text, quota);
    return { end: await end, ids };
  }, [text, quota]);
  const usual = await play(next);
  assert.deepEqual([usual.end, usual.ids.length], ["limit", quota]);

  // Every case is played before anything is judged: one that fails does not hide the others.
  const seen = [];
  for (const [when, most] of cases) {
    await worker.evaluate(() => self.start(true));
    await page.evaluate(([text, quota]) => { window.old = ask(text, quota); }, [given, most]);
    // The engine waits for the oldest answer. Under the larger quota another one follows it.
    const late = await until(() => worker.evaluate(() => self.late.length), "an answer held back");
    const shown = await page.evaluate(() => { old.stop(); return old.ids.length; });
    await until(() => worker.evaluate(() => self.cancelled), "the word of the page");
    const left = await worker.evaluate((count) => self.release(count), when === "before" ? late : 1);
    const end = await page.evaluate(() => old.end);
    let early = 0;
    if (left) {
      await page.evaluate(([text, quota]) => { window.fresh = ask(text, quota); }, [next, quota]);
      await until(() => page.evaluate(() => fresh.read), "the start of the next request");
      early = await page.evaluate(() => fresh.ids.length);
      await worker.evaluate((count) => self.release(count), left);
    }
    const after = left ? await page.evaluate(async () => ({ end: await fresh.end, ids: fresh.ids })) : await play(next);
    const more = await page.evaluate(() => old.ids.length) - shown;
    seen.push({ when, most, late, left, shown, end, tooLate: more, early, after });
    console.log(when, "the next request, at most", most, "tokens:", late, "answers late,", left, "of them still when it starts; stopped after",
      shown, "token, ended by", end, "with", more, "tokens more; the next one:", after.ids.join(" "));
  }
  for (const { when, most, late, left, shown, end, tooLate, early, after } of seen) {
    const name = when + ", " + most + " tokens";
    assert.deepEqual([late > 1, left > 0], [most === quota, when === "after"], name);
    assert.deepEqual({ shown, end, tooLate, early }, { shown: 1, end: "Cancelled", tooLate: 0, early: 0 }, name);
    assert.deepEqual(after, usual, name);
  }
  passed("bdd_w56_late_read");
} finally {
  await close();
}
