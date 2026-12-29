// The figures beside the chat, updated while the answer is written.
import { figures } from "./dialogue.mjs";
import { names } from "../machine.mjs";
import { context } from "../pictures/diagrams.mjs";
import { colours } from "../pictures/signs.mjs";

const get = (id) => document.getElementById(id);
const DASH = "–";
export const count = (value, digits = 0) =>
  value === null || !Number.isFinite(value) ? DASH
    : value.toLocaleString("en", { minimumFractionDigits: digits, maximumFractionDigits: digits });
export const time = (ms) =>
  ms === null ? DASH : ms < 1000 ? `${count(ms)} ms` : `${count(ms / 1000, 2)} s`;

// The line under an answer.
export function summary(run, extra) {
  const { first, speed } = figures(run);
  return [`${run.offsets.length} tokens`, speed && `${count(speed, 1)} tok/s`,
    first !== null && `first in ${time(first)}`, ...extra].filter(Boolean).join(" · ");
}

// Speed after each new token. A graphics card hands tokens over in groups, so
// tokens that arrived together share one point.
export function curve(offsets) {
  const points = [];
  for (let n = 2; n <= offsets.length; n++) {
    if (n < offsets.length && offsets[n] - offsets[n - 1] < 1) continue;
    const { speed } = figures({ offsets: offsets.slice(0, n) });
    if (speed !== null) points.push([n, speed]);
  }
  return points;
}

function draw(offsets) {
  const points = curve(offsets);
  if (points.length < 2) return "";
  const top = Math.max(...points.map(([, speed]) => speed)) * 1.1;
  const path = points.map(([n, speed]) => `${((n - 2) * 200) / 126} ${48 - (speed * 44) / top}`).join("L");
  return `<svg viewBox="0 0 200 50" preserveAspectRatio="none" fill="none" aria-hidden="true">` +
    `<path d="M${path}" stroke="${colours.ember}" stroke-width="3" vector-effect="non-scaling-stroke"/></svg>`;
}

export class Figures {
  constructor() {
    this.clear();
  }

  clear() {
    this.show({ offsets: [] });
  }

  show(run) {
    const { first, speed, reading, used } = figures(run);
    get("speed").textContent = count(speed, speed !== null && speed < 10 ? 2 : 1);
    get("first").textContent = time(first);
    get("reading").textContent = count(reading, reading !== null && reading < 10 ? 2 : 0);
    get("used").textContent = count(used);
    get("curve").innerHTML = draw(run.offsets);
    get("slots").innerHTML = context(run.input ?? 0, run.offsets.length);
  }

  engine(engine) {
    get("backend").textContent = engine.model ? names[engine.model.backend] : DASH;
    get("backend-note").textContent = engine.model?.fallback
      ? "The graphics card was refused, so the processor took over."
      : "The path picked for this device.";
    get("reserved").textContent = count(engine.memory() / 1048576);
    get("loaded").textContent = time(engine.loadMs);
  }
}
