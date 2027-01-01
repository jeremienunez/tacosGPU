// The home page: the console with the engine behind it, and four claims.
//
// - tokens/: raw values, then the theme and the layout, then components.
//   No other file holds a colour, a size or a duration: web/tests/site-tokens.mjs.
// - styles/: what all parts share, and the page under the chat.
// - chat/: the console, the model file, the conversation and its figures.
// - pictures/: everything drawn in signs.
// - machine.mjs: what the device offers and the path to ask the engine for.
// - copy.mjs: a text to the clipboard, or selected. nodes.mjs: one node.
// - models.mjs: the models of the menu, and the one that Auto picks.
// - build.mjs: puts the page, the engine and the fonts in one folder, with two files
//   that it writes: words.mjs, the text of the README, and files.mjs, what the files of
//   the models say, read by records.mjs. It writes these figures in the sentences too.
//
// The page is a caller of the public API, web/index.mjs, and of nothing under it.
import { Chat } from "./chat/chat.mjs";
import { Figures } from "./chat/figures.mjs";
import { Full } from "./chat/full.mjs";
import { Loader } from "./chat/loader.mjs";
import { Rings } from "./chat/rings.mjs";
import { Picker } from "./chat/picker.mjs";
import { Reasoning } from "./chat/reasoning.mjs";
import { copy } from "./copy.mjs";
import { choose, inspect, names } from "./machine.mjs";
import { fit, models, size } from "./models.mjs";
import { item } from "./nodes.mjs";
import { mount } from "./pictures/claims.mjs";
import { bytes } from "./pictures/signs.mjs";
import { Wall } from "./pictures/wall.mjs";
import { words } from "./words.mjs";

const get = (id) => document.getElementById(id);

// What this device offers: the header, the claim of the paths and the list of the models.
// Written again when a card is found late.
function describe(found) {
  const { path, why } = choose(found);
  const card = found.gpu ? found.gpu.name + (found.gpu.software ? ", emulated" : "") : "no adapter";
  get("backend").textContent = `${names[path]}, ${path === "webgpu" ? card : `${found.threads ?? 1} threads, one used`}`;
  get("why").textContent = why;
  get("device").textContent = `Here: ${card}, JSPI ${found.suspends ? "on" : "off"}, SIMD ${found.simd ? "on" : "off"}.`;
  const rows = [...document.querySelectorAll("[data-path]")];
  const picked = rows.findIndex((row) => row.dataset.path === path);
  rows.forEach((row, i) => {
    row.classList.toggle("refused", i < picked);
    if (i === picked) row.setAttribute("aria-current", "true");
    else row.removeAttribute("aria-current");
  });
  get("here").style.setProperty("--row", picked);
  get("path").classList.toggle("settled", picked > 0);
  // What a card takes for it before the first token, then what one more token of context takes.
  get("models").replaceChildren(...models.map((model) => {
    const row = document.createElement("div");
    row.append(item("dt", "", model.name), item("dd", "", size(model.fixed)),
      item("dd", "", fit(model, found).why), item("dd", "", `+ ${size(model.slot)} a token`));
    return row;
  }));
}

async function machine(chat) {
  const found = await inspect();
  describe(found);
  chat.picker = new Picker({ onModel: (model) => chat.use(model), onPath: (way) => chat.route(way), onCard: describe });
  chat.picker.look(found);
}

const wall = new Wall(get("wall"), get("halo"), document.querySelector(".mark path"), bytes(words));
const rings = new Rings(get("rings"), get("arch"), get("console"));
const loader = new Loader(get("loader"), get("console"));
const full = new Full(get("arch"), document.querySelectorAll(".top, .front ~ section"));
const chat = new Chat(new Figures({ rings, loader, wall }), full, new Reasoning());
get("copy").onclick = () => copy(get("copy"), get("commands"));
mount(document.querySelectorAll("[data-claim]"));
await Promise.all([machine(chat), chat.look()]);
