// W28: the movements of the console in Chrome, with motion on. The test holds the
// clock of each animation, so what it sees depends on no timer.
import assert from "node:assert/strict";
import { layout } from "./site-layout.mjs";

// Put the running animations that end at a share of their time. Returns their names.
const seek = (page, share) => page.evaluate((at) => document.getAnimations().filter((item) => {
  const { endTime } = item.effect.getComputedTiming();
  if (!Number.isFinite(endTime)) return false;
  item.pause();
  item.currentTime = endTime * at;
  if (at === 1) item.finish();
  return true;
}).map((item) => item.transitionProperty ?? item.animationName), share);
const set = (page, values) => page.evaluate((data) => {
  void document.querySelector("#arch").getBoundingClientRect();
  Object.assign(document.querySelector("#console").dataset, data);
}, values);
const top = (page) => page.evaluate(() => document.querySelector("#arch").getBoundingClientRect().top - document.querySelector(".top").getBoundingClientRect().bottom);
const field = (page) => page.evaluate(() => innerHeight - document.querySelector("#composer").getBoundingClientRect().bottom);

export async function motion(page) {
  assert.equal(await page.evaluate(() => matchMedia("(prefers-reduced-motion: reduce)").matches), false);
  await seek(page, 1);
  const low = await top(page);
  assert.ok(low > 100, `the console waits low: ${low}`);
  // The console rises with the first answer.
  await page.evaluate(async () => {
    void document.querySelector("#arch").getBoundingClientRect();
    const { Turn } = await import("/chat/turn.mjs");
    document.querySelector("#console").dataset.talked = "yes";
    new Turn("What is a GPU?").end("A processor with thousands of small cores.");
  });
  const names = await seek(page, 0.5);
  for (const name of ["margin-top", "min-height"]) assert.ok(names.includes(name), `${name}: ${names}`);
  const half = await top(page);
  assert.ok(half > 0 && half < low, `half way up: ${half} of ${low}`);
  assert.ok(await field(page) >= -1, "the field stays on screen");
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth), "no sideways scroll");
  await seek(page, 1);
  assert.ok(Math.abs(await top(page)) <= 1, "up under the header");
  // The rings follow in the next frame, through their observer.
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  assert.deepEqual(await layout(page), [], "layout after the rise");
  // The chat grows over the screen from the place it had.
  await page.evaluate(() => document.querySelector("#open").click());
  assert.ok((await seek(page, 0.5)).includes("grow"));
  assert.ok(await field(page) >= -1, "the field stays on screen while the chat grows");
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth), "no sideways scroll");
  await seek(page, 1);
  assert.deepEqual(await layout(page), [], "layout in full screen");
  await page.click("#back");
  await page.waitForFunction(() => !document.body.classList.contains("full"));
  await seek(page, 1);
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  assert.deepEqual(await layout(page), [], "layout back on the site");
  // The engine reads the file: one wave per sign, and it goes on until the state changes.
  await set(page, { load: "check" });
  const waves = await page.evaluate(() => document.getAnimations().filter((item) => item.animationName === "wave").map((item) => item.effect.getComputedTiming().iterations));
  assert.equal(waves.length, 128);
  assert.ok(waves.every((times) => times === Infinity));
  // Ready: the signs fold into three arches.
  await set(page, { load: "done" });
  await seek(page, 1);
  assert.deepEqual(await page.evaluate(() => ["#loader .sign", "#loader .band"].map((query) =>
    [...new Set([...document.querySelectorAll(query)].map((node) => getComputedStyle(node).opacity))])), [["0"], ["1"]]);
  // Ask turns over into Stop, and lands upright.
  await set(page, { load: "idle", state: "busy" });
  assert.ok((await seek(page, 0.5)).includes("over"));
  await seek(page, 1);
  assert.match(await page.evaluate(() => getComputedStyle(document.querySelector("#stop")).transform), /none|matrix\(1, 0, 0, 1, 0, 0\)/);
  assert.equal(await page.locator("#send").isVisible(), false);
  await set(page, { state: "empty", talked: "" });
  await page.evaluate(() => document.querySelector("#log").replaceChildren());
  await seek(page, 1);
  assert.ok(Math.abs(await top(page) - low) <= 1, "low again");
}

// W43 and W44: what the size of a figure says, measured on screen once it is at rest.
export async function sizes(page) {
  const [ours, theirs] = await page.evaluate(() => [...document.querySelectorAll(".lane b")].map((node) =>
    [Number(node.textContent), node.getBoundingClientRect().height]));
  assert.ok(Math.abs(theirs[1] / ours[1] - theirs[0] / ours[0]) < 0.01, `heights ${ours[1]} and ${theirs[1]} for ${ours[0]} and ${theirs[0]}`);
  const plan = await page.evaluate(() => [".plan .part", ".plan .figure b"].map((query) => getComputedStyle(document.querySelector(query)).opacity));
  assert.deepEqual(plan, ["0", "1"], "the step of the plan leaves with the movement");
  await page.evaluate(() => (document.querySelector("#figures").hidden = false));
  const seen = [];
  for (const share of [0, 0.5, 1]) {
    await page.evaluate((value) => document.querySelector("#speed").style.setProperty("--share", value), share);
    await seek(page, 1);
    seen.push(await page.evaluate(() => {
      const speed = document.querySelector("#speed");
      return [speed.getBoundingClientRect().height / speed.offsetHeight, document.querySelector("#first").getBoundingClientRect().left];
    }));
  }
  const least = seen[0][0];
  seen.forEach(([size, left], i) => {
    assert.ok(Math.abs(size - (least + ((1 - least) * i) / 2)) < 0.01, `size ${size} at step ${i}`);
    assert.equal(left, seen[0][1], "nothing moves beside the speed");
  });
  await page.evaluate(() => (document.querySelector("#figures").hidden = true));
}
