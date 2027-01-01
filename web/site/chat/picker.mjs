// The model menu: Auto or a model by name, then where it runs. The menu keeps the
// model for the next visit when the browser lets it.
import { menu, row } from "./menus.mjs";
import { graphics, ways } from "../machine.mjs";
import { AUTO, fit, models, pick, size } from "../models.mjs";
import { item } from "../nodes.mjs";

const KEY = "tacosgpu-choice";
const get = (id) => document.getElementById(id);

function recall() {
  try {
    return localStorage.getItem(KEY) ?? AUTO;
  } catch {
    return AUTO;
  }
}

function keep(id) {
  try {
    localStorage.setItem(KEY, id);
  } catch {
    // A private window can refuse storage: the choice lasts for this visit.
  }
}

export class Picker {
  // `onModel` gets a model, `onPath` the path to ask the engine for, `onCard` the device once a
  // card that the first answer missed is found.
  constructor({ onModel, onPath, onCard = () => {} }, list = models, browser = globalThis.navigator) {
    Object.assign(this, { list, onModel, onPath, onCard, browser, found: null, way: AUTO, choice: recall() });
    menu(get("model"), get("model-menu"), () => this.again());
    get("model-list").onchange = ({ target }) => {
      this.choice = target.value;
      keep(this.choice);
      this.apply(this.choice);
    };
    get("paths").onchange = ({ target }) => {
      this.way = target.value;
      this.look(this.found);
    };
  }

  // The device is known: name the pick, close what it cannot open.
  look(found) {
    this.found = found;
    const paths = ways(found);
    const way = paths.find(({ id }) => id === this.way);
    if (!this.cuts)
      get("paths").append(...(this.cuts = paths.map((one) => row("path", { ...one, why: "", on: one === way }, "cut"))));
    // A card found later opens its path.
    this.cuts.forEach((cut, at) => (cut.children[0].disabled = Boolean(paths[at].closed)));
    get("path-why").textContent = way.why;
    // On the processor by choice, the card is out of reach for every model.
    this.device = way.id === "cpu" ? { ...found, gpu: null } : found;
    const auto = pick(this.list);
    const rows = this.list.map((model) => {
      const { fits, why } = fit(model, this.device);
      return { id: model.id, name: model.name, why: why[0].toUpperCase() + why.slice(1), size: size(model.bytes), closed: fits === "no" };
    });
    const id = rows.some((one) => one.id === this.choice && !one.closed) ? this.choice : AUTO;
    const first = { id: AUTO, name: "Auto", why: `Takes ${auto.model.name}: ${auto.why}` };
    get("model-list").replaceChildren(...[first, ...rows].map((one) => row("model", { ...one, on: one.id === id })));
    this.onPath(way.path);
    this.apply(id);
  }

  // A browser that just started sometimes answers that it has no card: the menu asks again.
  async again() {
    if (!this.found || this.found.gpu || !this.browser?.gpu) return;
    const gpu = await graphics(this.browser.gpu);
    // A question left meanwhile: another path would close the engine under its answer.
    if (!gpu || get("model").disabled) return;
    const panel = get("model-menu");
    const held = panel.contains(document.activeElement);
    this.look({ ...this.found, gpu });
    if (held) panel.querySelector(":checked")?.focus({ preventScroll: true });
    this.onCard(this.found);
  }

  // Why the menu keeps this model closed here, if it does.
  closed(model) {
    const { fits, why } = fit(model, this.device);
    return fits === "no" ? why : undefined;
  }

  // The model of a file that the visitor opened: chosen for this visit, not kept for the next.
  show(model) {
    this.choice = model.id;
    this.look(this.found);
  }

  apply(id) {
    const model = this.list.find((one) => one.id === id) ?? pick(this.list).model;
    const cut = model.name.lastIndexOf(" ") + 1;
    const family = `${id === AUTO ? "Auto: " : ""}${model.name.slice(0, cut)}`;
    // A phone has room for the last word of the name.
    get("model-name").replaceChildren(item("span", "wide", family), model.name.slice(cut));
    this.onModel(model);
  }
}
