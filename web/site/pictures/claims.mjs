// Four claims, each shown by one movement. The markup is the final state, so
// nothing is missing without motion. A movement plays when it comes into view,
// and again on a click.
import { files } from "../files.mjs";
import { MIB } from "../machine.mjs";
import { size } from "../models.mjs";
import { CELL, bow, bytes, field, shape, stack, svg } from "./signs.mjs";

// Sources: q1.rs of the core for the block, files.mjs for the plan, docs/DEVICES.md for the
// session. The speeds are the 128-token row of the shared KV trial.
export const BLOCK = { weights: 128, packed: 18, plain: 512 };
// The plan of a graphics card for Bonsai 1.7B, which every device opens, at the context of its
// file: what it takes before the first token, and what the whole context takes.
const first = files["1.7b"];
const mib = (held) => Math.round(held / MIB);
export const PLAN = { fixed: mib(first.fixed), whole: mib(first.whole) };
export const SESSION = [["TacosGPU", 118.72], ["BitGPU", 93.41]];
// The figures that the sentences of the page say. The build writes each one in its place.
const tokens = (context) => context.toLocaleString("en");
export const said = {
  fixed: size(first.fixed), slot: size(first.slot), cache: size(first.whole - first.fixed),
  allowed: tokens(first.context), others: tokens(files["2b"].context),
};
const SECOND = 1000;
const LANE = { places: 120, columns: 30 };
// The field of the plan: so many arches, whatever each one holds.
const PLAN_FIELD = { columns: 32, arches: 384 };
const VISIBLE = 0.35;

// The size of a figure says its value. The number stands over its unit, so it can
// grow without moving it. `step` is what the figure says on the way.
const figure = (value, unit, step) =>
  `<p class="figure">${step ? `<i class="part" aria-hidden="true">${step}</i>` : ""}<b>${value}</b><span>${unit}</span></p>`;
const scale = (main, note) => `<div class="scale">${main}<p class="rest">${note}</p></div>`;
// Shares of the full size, for the lanes of the race and for the step of the plan.
export const sizes = {
  speed: () => SESSION.map(([, rate]) => rate / Math.max(...SESSION.map(([, other]) => other))),
  plan: () => [PLAN.fixed / PLAN.whole],
};

function pack() {
  const text = bytes("Local inference.");
  return `<div class="block">${svg(text.length, 8, stack(text, "col"))}</div><p class="gauge"><i class="was"></i><i class="now"></i></p>` +
    scale(figure(BLOCK.packed, "bytes"), `<b>${BLOCK.plain}</b> bytes in F32`);
}

function plan() {
  const { fixed, whole } = PLAN;
  // The arches are the whole context: the tables first, then the cache that the tokens add.
  const taken = Math.round((fixed / whole) * PLAN_FIELD.arches);
  const parts = [[taken, "file"], [PLAN_FIELD.arches - taken, "kv"]];
  return `<div class="mib">${field(parts, PLAN_FIELD.columns)}</div>` +
    scale(figure(whole, "MiB", fixed), "with the whole context of the file");
}

// Token i lands at i / rate, so each lane plays at its own measured speed.
export const landing = (i, rate) => (i * SECOND) / rate;
function speed() {
  return SESSION.map(([name, rate], lane) => {
    const places = Array.from({ length: LANE.places }, (_, i) =>
      shape(i < Math.round(rate) ? "tok" : "idle",
        bow((i % LANE.columns) * CELL, Math.floor(i / LANE.columns) * CELL, true)));
    return `<div class="lane l${lane}"><p><b>${rate}</b><span>${name}</span></p>` +
      `<div class="ink">${svg(LANE.columns, LANE.places / LANE.columns, places.join(""))}</div></div>`;
  }).join("");
}

export const pictures = { pack, plan, speed };

// The content policy refuses style attributes in markup, so timings are set here.
function time(item) {
  item.querySelectorAll(".col").forEach((column, i) => column.style.setProperty("--i", i));
  sizes[item.dataset.claim]?.().forEach((size, n) => item.querySelectorAll(".lane, .figure")[n].style.setProperty("--size", size));
  item.querySelectorAll(".lane").forEach((lane, n) =>
    lane.querySelectorAll(".tok").forEach((token, i) =>
      token.style.setProperty("--at", `${landing(i, SESSION[n][1]).toFixed(0)}ms`)));
}

function play(item) {
  item.classList.remove("armed", "play");
  // Read the layout, so the browser restarts the movement.
  void item.offsetWidth;
  item.classList.add("play");
}

export function mount(items, still = matchMedia("(prefers-reduced-motion: reduce)").matches) {
  for (const item of items) {
    const draw = pictures[item.dataset.claim];
    if (draw) item.querySelector(".proof").innerHTML = draw();
    time(item);
  }
  if (still) return;
  const seen = new IntersectionObserver((entries) => {
    for (const { target, isIntersecting } of entries) {
      if (!isIntersecting) continue;
      seen.unobserve(target);
      play(target);
    }
  }, { threshold: VISIBLE });
  for (const item of items) {
    item.classList.add("armed");
    seen.observe(item);
    item.querySelector(".proof").addEventListener("click", () => play(item));
  }
}
