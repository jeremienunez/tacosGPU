// W16: what is wrong with the layout of the home page in Chrome, in words, and
// the page at each size with the widest values. Used by site-browser.mjs.
import assert from "node:assert/strict";

const SIZES = [[1920, 1080], [1440, 900], [1100, 800], [1024, 768], [768, 1024], [390, 844], [360, 640], [1440, 900]];

// Nothing scrolls sideways, no text is cut, and the parts of the first screen
// don't cover each other. Returns what is wrong, in words.
export const layout = (page) => page.evaluate(() => {
  const found = [];
  const root = document.documentElement;
  if (root.scrollWidth > root.clientWidth) found.push(`page ${root.scrollWidth} > ${root.clientWidth}`);
  for (const item of document.querySelectorAll("h1, h2, h3, p, b, span, button, .action, dd, dt, li:not(.turn)"))
    if (item.scrollWidth > item.clientWidth + 1 && getComputedStyle(item).display !== "inline" &&
      getComputedStyle(item).clipPath === "none")
      found.push(`cut: ${item.id || item.tagName} "${item.textContent.slice(0, 40)}"`);
  const box = (query) => document.querySelector(query).getBoundingClientRect();
  const apart = (a, b) => a.right <= b.left + 1 || b.right <= a.left + 1 || a.bottom <= b.top + 1 || b.bottom <= a.top + 1;
  const wide = getComputedStyle(document.querySelector("#figures")).position === "absolute";
  const parts = [".top", "#arch", ".pack", ".plan", ".arcade", ".floor"];
  if (wide && box("#figures").width) parts.push("#figures");
  parts.forEach((a, i) => parts.slice(i + 1).forEach((b) => {
    if (!apart(box(a), box(b))) found.push(`${a} covers ${b}`);
  }));
  const [sheet, field] = [box("#console"), box("#composer")];
  if (field.bottom > sheet.bottom + 1) found.push("the message box leaves the console");
  // The corners of the arch are round: words must stay on the paper.
  const paper = getComputedStyle(document.querySelector("#console"));
  const r = parseFloat(paper.borderTopLeftRadius);
  for (const item of document.querySelectorAll(".dome b, .hello, .ask, .ans")) {
    const range = document.createRange();
    range.selectNodeContents(item);
    for (const line of range.getClientRects()) {
      const [x, y] = [line.left - sheet.left, line.top - sheet.top];
      if (line.width && x < r && y < r && Math.hypot(r - x, r - y) > r) found.push(`off the arch: "${item.textContent.slice(0, 30)}"`);
    }
  }
  // The rings follow the box that the layout gives them.
  const [ring, view] = [box("#rings"), document.querySelector("#rings svg").viewBox.baseVal];
  if (Math.abs(ring.width - view.width) > 1 || Math.abs(ring.height - view.height) > 1) found.push("the rings lost the arch");
  return found;
});

export async function everySize(page, shot) {
  // A conversation with the widest values each figure can take.
  await page.evaluate(() => {
    const widest = { speed: "118.72", first: "12.86 s", reading: "1,343", used: "512 / 512", reserved: "344 / 384",
      backend: "WASM SIMD, WebGPU refused: BackendUnavailable, ready in 12.63 s" };
    for (const [id, text] of Object.entries(widest)) document.getElementById(id).textContent = text;
    const turn = document.createElement("li");
    turn.className = "turn last";
    turn.innerHTML = '<p class="ask">What is a GPU, in two sentences?</p><p class="ans"></p>';
    turn.lastChild.textContent = "A processor with thousands of small cores that run one program on different data. ".repeat(6);
    document.querySelector("#log").append(turn);
    turn.append(document.querySelector("#figures"));
    document.querySelector("#figures").hidden = false;
  });
  for (const [width, height] of SIZES) {
    await page.setViewportSize({ width, height });
    for (const talked of ["", "yes"]) {
      await page.evaluate((value) => {
        document.querySelector("#console").dataset.talked = value;
        document.querySelector("#log").hidden = !value;
        scrollTo(0, 0);
      }, talked);
      await page.waitForTimeout(150);
      assert.deepEqual(await layout(page), [], `layout at ${width} x ${height}, ${talked ? "talking" : "first visit"}`);
      assert.ok(await page.evaluate(() => document.querySelector("#composer").getBoundingClientRect().bottom <= innerHeight + 1),
        `the message box is on the first screen at ${width} x ${height}`);
    }
    await shot(`layout-${width}`);
  }
}
