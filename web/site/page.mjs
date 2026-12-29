// The home page: the console with the engine behind it, and four claims.
//
// - tokens/: raw values, then the theme and the layout, then components.
//   No other file holds a colour, a size or a duration: web/tests/site-tokens.mjs.
// - styles/: what all parts share, and the page under the chat.
// - chat/: the console, the model file, the conversation and its figures.
// - pictures/: everything drawn in signs.
// - machine.mjs: what the device offers and the path to ask the engine for.
// - models.mjs: the models of the menu, and the one that Auto picks.
// - build.mjs: puts the page, the engine and the fonts in one folder.
//
// The page is a caller of the public API, web/index.mjs, and of nothing under it.
import { Chat } from "./chat/chat.mjs";
import { Figures } from "./chat/figures.mjs";
import { Rings } from "./chat/rings.mjs";
import { Picker } from "./chat/picker.mjs";
import { choose, inspect, names } from "./machine.mjs";
import { fit, models, size } from "./models.mjs";
import { mount, wall } from "./pictures/claims.mjs";
import { CELL } from "./pictures/signs.mjs";

const get = (id) => document.getElementById(id);
const COPIED = 1600;

// The wall behind the console spells the description of the page.
function paint() {
  const words = document.querySelector("meta[name=description]").content;
  const cell = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--cell")) || CELL;
  const { width, height } = get("wall").getBoundingClientRect();
  const [columns, rows] = [Math.ceil(width / cell), Math.ceil(height / cell)];
  if (`${columns} ${rows}` === get("wall").dataset.size) return;
  get("wall").dataset.size = `${columns} ${rows}`;
  get("wall").innerHTML = wall(`${words} `.repeat(Math.ceil((columns * rows) / 8 / words.length)), columns, rows);
}

function item(name, words) {
  const node = document.createElement(name);
  node.textContent = words;
  return node;
}

async function machine(chat) {
  const found = await inspect();
  const { path, why } = choose(found);
  chat.path = path;
  const card = found.gpu ? found.gpu.name + (found.gpu.software ? ", emulated" : "") : "no adapter";
  get("backend").textContent = `${names[path]}, ${path === "webgpu" ? card : `${found.threads ?? 1} threads, one used`}`;
  get("why").textContent = why;
  get("device").textContent = `Here: ${card}, JSPI ${found.suspends ? "on" : "off"}, SIMD ${found.simd ? "on" : "off"}.`;
  const rows = [...document.querySelectorAll("[data-path]")];
  const picked = rows.findIndex((row) => row.dataset.path === path);
  rows.forEach((row, i) => {
    row.classList.toggle("refused", i < picked);
    if (i === picked) row.setAttribute("aria-current", "true");
  });
  get("here").style.setProperty("--row", picked);
  get("path").classList.toggle("settled", picked > 0);
  get("models").replaceChildren(...models.map((model) => {
    const row = document.createElement("div");
    row.append(item("dt", model.name), item("dd", size(model.plan)), item("dd", fit(model, found).why));
    return row;
  }));
  new Picker((model) => chat.use(model)).look(found);
}

const chat = new Chat(new Figures(new Rings(get("rings"), get("arch"), get("console"))));
get("copy").onclick = async () => {
  try {
    await navigator.clipboard.writeText(get("commands").textContent);
    get("copy").textContent = "Copied";
  } catch {
    getSelection().selectAllChildren(get("commands"));
    get("copy").textContent = "Selected";
  }
  setTimeout(() => (get("copy").textContent = "Copy"), COPIED);
};
paint();
new ResizeObserver(paint).observe(get("wall"));
mount(document.querySelectorAll("[data-claim]"));
await Promise.all([machine(chat), chat.look()]);
