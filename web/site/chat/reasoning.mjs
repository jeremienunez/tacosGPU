// How the engine should answer: straight away, in steps or after a thought, and
// at what length. A mode is a system message, or an option that the engine has
// to announce in `can` (engine.mjs). Closed until then, with the reason.
import { menu, row } from "./menus.mjs";
import { item } from "../nodes.mjs";

const get = (id) => document.getElementById(id);
// Tokens of thought asked for, within what the engine allows.
const THOUGHT = 96;

export const modes = [
  { id: "direct", name: "Direct", why: "The answer, straight away" },
  { id: "steps", name: "Step by step", why: "Writes its steps, then the answer. Takes more tokens",
    system: "Think step by step. Number the steps, then give the answer." },
  { id: "think", name: "Think first", why: "Thinks apart, then answers", needs: "think" },
];
export const lengths = [
  { id: "full", name: "Full" },
  { id: "short", name: "One sentence", system: "Give the answer in one sentence." },
];

export const ready = (mode, can) => !mode.needs || Boolean(can[mode.needs]);

// What a question brings with it. Nothing, by default.
export function request({ mode, length }, can) {
  const picked = [modes.find(({ id }) => id === mode), lengths.find(({ id }) => id === length)];
  const system = picked.map((one) => one.system).filter(Boolean).join(" ");
  const think = picked[0].needs === "think" && ready(picked[0], can);
  return { ...(system && { system }), ...(think && { think: { budget: Math.min(THOUGHT, can.think.budget[1]) } }) };
}

export class Reasoning {
  constructor() {
    Object.assign(this, { mode: "direct", length: "full" });
    menu(get("mode"), get("mode-menu"));
    get("lengths").append(...lengths.map((one) => row("length", { ...one, on: one.id === this.length }, "cut")));
    get("mode-menu").onchange = ({ target }) => {
      this[target.name] = target.value;
      this.name();
    };
  }

  // The engine that is open, or that will be, says what it can do.
  look(can) {
    if (!ready(modes.find(({ id }) => id === this.mode), can)) this.mode = "direct";
    get("mode-list").replaceChildren(...modes.map((mode) => {
      const open = ready(mode, can);
      return row("mode", { ...mode, why: open ? mode.why : "Not in this engine yet", closed: !open, on: mode.id === this.mode });
    }));
    this.name();
  }

  name() {
    const mode = modes.find(({ id }) => id === this.mode).name;
    get("mode-name").replaceChildren(mode, item("span", "wide", this.length === "short" ? ", one sentence" : ""));
  }

  request(can) {
    return request(this, can);
  }
}
