// How the engine should answer: straight away, in steps or after a thought, and at what
// length. A mode is a system message, or asks the model for its thought. Only a model that
// thinks, as `can.think` says (engine.mjs), is asked anything about it: the choice is closed to
// the others, with the reason. The choice holds until the visitor makes another one.
import { menu, row } from "./menus.mjs";
import { item } from "../nodes.mjs";

const get = (id) => document.getElementById(id);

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

// The mode in use: the chosen one, or Direct for a model that cannot take it. The choice is
// kept, and is back with a model that can.
const inUse = (id, can) => modes.find((mode) => mode.id === id && ready(mode, can)) ?? modes[0];

// What a question brings with it: nothing, by default. A model that thinks is told each time
// whether to: left unsaid, its chat template would decide.
export function request({ mode, length }, can) {
  const picked = [inUse(mode, can), lengths.find(({ id }) => id === length)];
  const system = picked.map((one) => one.system).filter(Boolean).join(" ");
  return { ...(system && { system }), ...(can.think && { think: picked[0].needs === "think" }) };
}

export class Reasoning {
  constructor() {
    Object.assign(this, { mode: "direct", length: "full", can: {} });
    menu(get("mode"), get("mode-menu"));
    get("lengths").append(...lengths.map((one) => row("length", { ...one, on: one.id === this.length }, "cut")));
    get("mode-menu").onchange = ({ target }) => {
      this[target.name] = target.value;
      this.name();
    };
  }

  // The engine that is open, or that will be, says what it can do.
  look(can) {
    this.can = can;
    const on = inUse(this.mode, can);
    get("mode-list").replaceChildren(...modes.map((mode) => {
      const open = ready(mode, can);
      const why = open ? mode.why : "This model does not think before it answers";
      return row("mode", { ...mode, why, closed: !open, on: mode === on });
    }));
    this.name();
  }

  name() {
    const { name } = inUse(this.mode, this.can);
    get("mode-name").replaceChildren(name, item("span", "wide", this.length === "short" ? ", one sentence" : ""));
  }

  request(can) {
    return request(this, can);
  }
}
