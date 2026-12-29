// The model menu: Auto, or a model that the visitor names, and one arch for the
// weight of each. It keeps the choice for the next visit when the browser lets it.
import { weights } from "./weaves.mjs";
import { AUTO, fit, models, pick, size } from "../models.mjs";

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
  constructor(onPick, list = models) {
    Object.assign(this, { list, onPick, device: null });
    get("model").onchange = () => {
      keep(get("model").value);
      this.apply();
    };
  }

  // The device is known: name the pick, close what it cannot open.
  look(device) {
    this.device = device;
    const auto = pick(device, this.list);
    const rows = this.list.map((model) => {
      const { fits, why } = fit(model, device);
      const row = new Option(`${model.name}, ${size(model.bytes)}${fits === "yes" ? "" : `, ${why}`}`, model.id);
      row.disabled = fits === "no";
      return row;
    });
    get("model").replaceChildren(new Option(`Auto: ${auto.model.name}`, AUTO), ...rows);
    const before = recall();
    const known = rows.find((row) => row.value === before && !row.disabled);
    get("model").value = known ? before : AUTO;
    this.apply();
  }

  apply() {
    const id = get("model").value;
    const chosen = this.list.find((model) => model.id === id);
    const { model, why } = chosen ? { model: chosen, why: fit(chosen, this.device).why } : pick(this.device, this.list);
    get("model-why").textContent = why;
    get("sizes").innerHTML = weights(this.list, model);
    this.onPick(model);
  }
}
