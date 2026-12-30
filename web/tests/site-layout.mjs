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
  const [sheet, field, dock] = [box("#console"), box("#composer"), box(".dock")];
  // The copper band runs from one edge of the sheet to the other, a question
  // comes out of the left edge and a failure out of the right one.
  if (Math.abs(dock.left - sheet.left) > 1 || Math.abs(dock.right - sheet.right) > 1) found.push("the band leaves the edges");
  for (const item of document.querySelectorAll("#log:not([hidden]) .ask"))
    if (Math.abs(item.getBoundingClientRect().left - sheet.left) > 1 || item.getBoundingClientRect().right > sheet.right) found.push("a question left its edge");
  if (box("#trouble").width && Math.abs(box("#trouble").right - sheet.right) > 1) found.push("the failure left its edge");
  for (const item of document.querySelectorAll("#send, #stop, #model"))
    if (item.getBoundingClientRect().width && !(item.getBoundingClientRect().right <= dock.right && item.getBoundingClientRect().bottom <= dock.bottom + 1)) found.push(`${item.id} leaves the band`);
  if (field.bottom > sheet.bottom + 1) found.push("the message box leaves the console");
  // The corners of the arch are round: words must stay on the paper.
  const paper = getComputedStyle(document.querySelector("#console"));
  const r = parseFloat(paper.borderTopLeftRadius);
  for (const item of document.querySelectorAll(".dome b, .hello, .ask, .ans, .error")) {
    const range = document.createRange();
    range.selectNodeContents(item);
    for (const line of range.getClientRects()) {
      const [x, y] = [line.left - sheet.left, line.top - sheet.top];
      if (line.width && x < r && y < r && Math.hypot(r - x, r - y) > r) found.push(`off the arch: "${item.textContent.slice(0, 30)}"`);
    }
  }
  // The mark of the wall and the arch share a centre, and the wall stays behind.
  const [halo, arch, wall] = [box("#halo"), box("#arch"), document.querySelector("#wall")];
  if (Math.abs(halo.left + halo.width * 0.494 - (arch.left + arch.right) / 2) > 2) found.push("the mark left the centre of the arch");
  for (const [x, y] of [[0.5, 0.5], [0.5, 0.1], [0.1, 0.9]]) {
    const [left, top] = [arch.left + arch.width * x, arch.top + arch.height * y];
    if (top > 0 && top < innerHeight && wall.contains(document.elementFromPoint(left, top))) found.push("the wall covers the arch");
  }
  // The rings follow the box that the layout gives them.
  const [ring, view] = [box("#rings"), document.querySelector("#rings svg").viewBox.baseVal];
  if (Math.abs(ring.width - view.width) > 1 || Math.abs(ring.height - view.height) > 1) found.push("the rings lost the arch");
  return found;
});

export async function everySize(page, shot) {
  // A conversation with the widest values each figure can take: an exchange that is
  // folded, a long one, and a failure under it.
  await page.evaluate(async () => {
    const { Turn } = await import("/chat/turn.mjs");
    const widest = { speed: "118.72", first: "12.86 s", reading: "1,343", used: "512 / 512", reserved: "344 / 384",
      backend: "WASM SIMD, WebGPU refused: BackendUnavailable, ready in 12.63 s" };
    for (const [id, text] of Object.entries(widest)) document.getElementById(id).textContent = text;
    new Turn("My name is Ada. Remember it, and tell me what a graphics card does for a language model.").end("Hello Ada.");
    const turn = new Turn("What is a GPU, in two sentences?");
    turn.end("A processor with thousands of small cores that run one program on different data. ".repeat(6));
    document.querySelector("#trouble").textContent = "The graphics card stopped answering. Send your message again to restart it.";
    turn.item.append(document.querySelector("#figures"));
    document.querySelector("#figures").hidden = false;
  });
  for (const [width, height] of SIZES) {
    await page.setViewportSize({ width, height });
    const tops = [];
    for (const talked of ["", "yes"]) {
      await page.evaluate((value) => {
        document.querySelector("#console").dataset.talked = value;
        document.querySelector("#log").hidden = document.querySelector("#trouble").hidden = !value;
        scrollTo(0, 0);
      }, talked);
      await page.waitForTimeout(150);
      assert.deepEqual(await layout(page), [], `layout at ${width} x ${height}, ${talked ? "talking" : "first visit"}`);
      assert.ok(await page.evaluate(() => document.querySelector("#composer").getBoundingClientRect().bottom <= innerHeight + 1),
        `the message box is on the first screen at ${width} x ${height}`);
      tops.push(await page.evaluate(() => document.querySelector("#arch").getBoundingClientRect().top));
      if (!talked) await shot(`first-${width}`);
    }
    // Down to its foot, the wall fills what shows behind the console.
    const gaps = await page.evaluate(() => {
      const [front, wall] = [".front", "#wall"].map((query) => document.querySelector(query));
      const end = front.getBoundingClientRect().bottom - innerHeight;
      return [0, 0.25, 0.5, 0.75, 1].map((part) => {
        scrollTo(0, Math.max(0, end * part));
        return Math.round(Math.min(innerHeight, front.getBoundingClientRect().bottom) - wall.getBoundingClientRect().bottom);
      }).filter((gap) => gap > 1);
    });
    assert.deepEqual(gaps, [], `W32, bare ground under the wall at ${width} x ${height}`);
    await page.evaluate(() => scrollTo(0, 0));
    // Low on a first visit, up under the header once there is an answer to read.
    const room = await page.evaluate(() => [document.querySelector(".top").getBoundingClientRect().bottom,
      document.querySelectorAll("#wall .trace").length, parseFloat(getComputedStyle(document.querySelector("#wall svg")).opacity)]);
    assert.ok(tops[0] >= tops[1] && Math.abs(tops[1] - room[0]) <= 1, `the arch rises at ${width} x ${height}: ${tops}`);
    assert.ok(room[1] > 0 && room[2] < 1, `the wall steps back at ${width} x ${height}: ${room}`);
    if (width === 1440) assert.ok(tops[0] - tops[1] > 100, `room for the mark: ${tops}`);
    await shot(`layout-${width}`);
  }
}
