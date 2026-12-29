// The home page: the console with the engine behind it, and four claims.
//
// - tokens/: raw values, then the theme and the layout, then components.
//   No other file holds a colour, a size or a duration: web/tests/site-tokens.mjs.
// - styles/: what all parts share, and the page under the chat.
// - chat/: the console, the model file, the conversation and its figures.
// - pictures/: everything drawn in signs.
// - machine.mjs: what the device offers and the path to ask the engine for.
// - models.mjs: the models of the menu, and the one that Auto picks.
// - build.mjs: puts the page, the engine, the fonts and words.mjs, the text of
//   the README, in one folder.
//
// The page is a caller of the public API, web/index.mjs, and of nothing under it.
import { Chat } from "./chat/chat.mjs";
import { Figures } from "./chat/figures.mjs";
import { Loader } from "./chat/loader.mjs";
import { Rings } from "./chat/rings.mjs";
import { Picker } from "./chat/picker.mjs";
import { choose, inspect, names } from "./machine.mjs";
import { fit, models, size } from "./models.mjs";
import { mount } from "./pictures/claims.mjs";
import { bytes } from "./pictures/signs.mjs";
import { Wall } from "./pictures/wall.mjs";
import { words } from "./words.mjs";

const get = (id) => document.getElementById(id);
const COPIED = 1600;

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

const wall = new Wall(get("wall"), get("halo"), document.querySelector(".mark path"), bytes(words));
const rings = new Rings(get("rings"), get("arch"), get("console"));
const loader = new Loader(get("loader"), get("console"));
const chat = new Chat(new Figures({ rings, loader, wall }));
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
mount(document.querySelectorAll("[data-claim]"));
await Promise.all([machine(chat), chat.look()]);
