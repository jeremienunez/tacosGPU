import { test } from "node:test";
import assert from "node:assert/strict";
import { calibrate } from "../calibrate.mjs";

// Inject the function exactly as in the worker, with a controllable clock.
function embedded(now = () => 0) {
  return Function("performance", `"use strict"; return (${calibrate.toString()})`)({ now });
}

test("the same worker function can independently select each stripe or keep the original", async () => {
  const run = embedded();
  for (let threshold = 1; threshold <= 481; threshold += 32) {
    const result = await run(async (n, shared) => shared ? (n >= threshold ? 1.6 : 2.4) : 2);
    assert.equal(result.threshold, threshold);
    assert.equal(result.reason, "shared");
    const lengths = [481, 511];
    for (let n = 449; n >= Math.max(1, threshold - 32); n -= 32) lengths.push(n);
    assert.deepEqual(result.samples.map(s => s.length), lengths);
  }
  const result = await run(async (_, shared) => shared ? 2.4 : 2);
  assert.equal(result.threshold, null);
  assert.equal(result.reason, "original");
});

test("a loss interrupts earlier wins and the last part of stripe 16 can still win", async () => {
  for (const [loss, expected] of [[481, 497], [511, null], [449, 481], [129, 161]]) {
    const result = await embedded()(async (n, shared) => shared ? (n === loss ? 3 : 1) : 2);
    assert.equal(result.threshold, expected);
    assert.ok(result.samples.every(s => s.length >= Math.min(loss, 481)));
  }
});

test("matched batches alternate, ignore warm-up, and respect the work cap on a fast GPU", async () => {
  let elapsed = 0;
  const calls = [];
  const result = await embedded(() => elapsed)(async (n, shared, repeats) => {
    calls.push([n, shared, repeats]);
    // Cold start deliberately favours the original.
    const ms = calls.length <= 2 ? (shared ? 60 : 1) : repeats * (shared ? 0.002 : 0.003);
    elapsed += ms;
    return ms;
  });
  assert.equal(result.threshold, 1);
  assert.equal(calls.length, 140);
  assert.ok(elapsed < 400);
  assert.deepEqual(calls.slice(0, 4), [[481,false,16], [481,true,16], [481,true,96], [481,false,96]]);
  for (let i = 0; i < calls.length; i += 2) {
    const [n, first, repeats] = calls[i];
    assert.equal(first, i % 4 === 2);
    assert.deepEqual(calls[i + 1], [n, !first, repeats]);
    assert.ok(Number.isInteger(repeats) && repeats >= 1 && repeats <= 512);
  }
  for (const sample of result.samples) {
    assert.equal(sample.repeats, 512);
    assert.equal(sample.wins, 4);
    assert.equal(sample.originalMs, 1.536);
    assert.equal(sample.sharedMs, 1.024);
    assert.ok(Math.abs(sample.gainPct - 100 / 3) < 1e-10);
  }
  assert.deepEqual(JSON.parse(JSON.stringify(result)), result);
});

test("simulated 0.1 ms clock on the tail sweep from profile/timings.csv", async () => {
  const us = {481: [47.616,42.496], 511: [69.632,56.064], 449: [34.816,37.888]};
  let elapsed = 0;
  const tick = () => Math.floor(elapsed * 10);
  const result = await embedded(() => tick() / 10)(async (n, shared, repeats) => {
    const before = tick();
    elapsed += 0.3 + repeats * us[n][Number(shared)] / 1000;
    return (tick() - before) / 10;
  });
  assert.equal(result.threshold, 481);
  assert.ok(result.samples[0].repeats > result.samples[2].repeats);
});

test("one outlier is tolerated, large paired dispersion is inconclusive", async () => {
  for (const [times, expected] of [[[1.6,1.58,1.62,8], 481], [[0.7,1.7,1.9,3], null]]) {
    let i = 0;
    const result = await embedded()(async (n, shared) => {
      const index = i++;
      if (index < 4 || n < 481 || !shared) return 2;
      return times[Math.floor((index - 4) / 2) % 4];
    });
    assert.equal(result.samples[0].wins, 3);
    assert.equal(result.threshold, expected);
    assert.equal(result.reason, expected ? "shared" : "inconclusive");
  }
});

test("ties, small margins, coarse clock effects and order bias keep the original", async () => {
  let i = 0;
  for (const measure of [
    async () => 2,
    async (_, shared) => shared ? 9.6 : 10,
    async (_, shared) => shared ? 0.2 : 0.3,
    async () => i++ % 2 ? 2 : 1,
  ]) {
    const result = await embedded()(measure);
    assert.equal(result.threshold, null);
    assert.equal(result.reason, "inconclusive");
  }
});

test("invalid warm-up or probe data discard any partial decision", async () => {
  for (const bad of [NaN, Infinity, -1, 0, "0.5", null, undefined]) {
    for (const index of [1, 4, 6, 20, 23]) {
      let calls = 0;
      const result = await embedded()(async (_, shared) => ++calls === index ? bad : shared ? 1 : 2);
      assert.equal(calls, index);
      assert.equal(result.threshold, null);
      assert.equal(result.reason, "invalid");
      assert.deepEqual(JSON.parse(JSON.stringify(result)), result);
    }
  }
  assert.equal((await embedded()(async () => 0.01)).reason, "invalid");
});

test("the deadline stops scheduling between batches, even after a promising tail", async () => {
  for (const stop of [1, 2, 20, 21, 28]) {
    let elapsed = 0, calls = 0;
    const result = await embedded(() => elapsed)(async (_, shared) => {
      if (++calls === stop) elapsed = 400;
      return shared ? 1 : 2;
    });
    assert.equal(calls, stop);
    assert.equal(result.threshold, null);
    assert.equal(result.reason, "budget");
  }
  assert.equal((await embedded()(async () => 401)).reason, "budget");
});

test("a rejected GPU batch propagates unchanged even when it overruns the budget", async () => {
  const failure = new Error("device lost");
  await assert.rejects(calibrate(async () => { throw failure; }), e => e === failure);
  let elapsed = 0;
  await assert.rejects(embedded(() => elapsed)(async n => {
    if (n === 511) {
      elapsed = 401;
      throw failure;
    }
    return 2;
  }), e => e === failure);
});

test("refine only a winning tail and do not bridge a failed or uncertain probe", async () => {
  for (const [cut,threshold] of [[497,497],[505,505],[511,null]]) {
    const result = await embedded()(async (n,shared) => shared ? (n>=cut ? 4 : 5) : 5);
    assert.deepEqual(result.samples.map(s=>s.length),cut===511?[481,511,505]:[481,511,505,497]);
    assert.equal(result.threshold,threshold);
  }
  const bad = await embedded()(async (n,shared)=>n===497?NaN:shared && n>481 ? 4 : 5);
  assert.equal(bad.reason,"invalid");
  assert.equal(bad.threshold,null);
});
