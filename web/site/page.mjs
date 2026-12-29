// The page around the chat: pictures, the machine, the small demonstrations.
//
// - chat/: the console, the model file, the conversation and its figures.
// - pictures/: everything drawn in signs.
// - machine.mjs: what the device offers and the path to ask the engine for.
// - build.mjs: puts the page, the engine and the fonts in one folder.
//
// The page is a caller of the public API, web/index.mjs, and of nothing under it.
import { mount } from "./pictures/block.mjs";
import { Chat } from "./chat/chat.mjs";
import { Figures } from "./chat/figures.mjs";
import { choose, inspect, models, names, verdict } from "./machine.mjs";
import { loop, memory } from "./pictures/diagrams.mjs";
import { banner, edge, wall } from "./pictures/walls.mjs";

const get = (id) => document.getElementById(id);
const text = new TextEncoder().encode(get("lead").textContent.replace(/\s+/g, " ").trim() + " ");

let width = 0;
function paint() {
  const now = document.documentElement.clientWidth;
  if (now === width) return;
  width = now;
  get("wall").innerHTML = banner(now, get("top").clientHeight, text);
  get("foot").innerHTML = wall(now, now < 700 ? 300 : 460, text);
  get("loop").innerHTML = loop(get("loop").clientWidth);
  for (const item of document.querySelectorAll(".edge")) item.innerHTML = edge(now, item.dataset.colour, text);
  reserve();
}

// Any wall can be read: point at a block, get its 16 bytes back.
function readable(parent) {
  let lit;
  const read = ({ target }) => {
    const block = target.closest?.("[data-block]");
    if (!block || block === lit) return;
    lit?.classList.remove("lit");
    lit = block;
    lit.classList.add("lit");
    const start = Number(block.dataset.block) * 16;
    get("read").textContent = new TextDecoder().decode(
      Uint8Array.from({ length: 16 }, (_, i) => text[(start + i) % text.length]),
    );
  };
  parent.addEventListener("pointermove", read);
  parent.addEventListener("pointerdown", read);
}

function reserve() {
  const tokens = Number(get("context").value);
  const cache = (tokens * 224) / 1024;
  get("bytes").innerHTML = memory(get("bytes").clientWidth, tokens);
  get("tokens").textContent = tokens.toLocaleString("en");
  get("cache").textContent = cache.toFixed(cache < 10 ? 1 : 0);
  get("total").textContent = (236.8 + cache).toFixed(1);
}

function cell(name, words) {
  const item = document.createElement(name);
  item.textContent = words;
  return item;
}

async function machine(chat) {
  const found = await inspect();
  const { path, why } = choose(found);
  chat.path = path;
  get("choice").textContent = names[path];
  get("console-choice").textContent = `Picked for this device: ${names[path]}`;
  get("why").textContent = why;
  get("gpu").textContent = !found.gpu ? "Not available"
    : found.gpu.name + (found.gpu.software ? ", emulated" : "");
  get("cpu").textContent = (found.threads ? `${found.threads} threads, the engine uses one` : "One thread used") +
    (found.simd ? ", SIMD" : ", no SIMD");
  for (const item of document.querySelectorAll("[data-path]"))
    if (item.dataset.path === path) item.setAttribute("aria-current", "true");
  get("models").replaceChildren(...models.map((model) => {
    const row = document.createElement("tr");
    row.className = model.runs ? "runs" : "";
    const size = (mib) => `${mib.toLocaleString("en", { maximumFractionDigits: 0 })} MiB`;
    const head = cell("th", model.name);
    head.scope = "row";
    row.append(head, cell("td", size(model.mib)), cell("td", size(model.plan)), cell("td", verdict(model, found)));
    return row;
  }));
}

const chat = new Chat(new Figures(), text);
const own = mount(get("own"), { bar: true });
get("words").oninput = () => own(get("words").value);
own(get("words").value);
get("context").oninput = reserve;
get("copy").onclick = async () => {
  try {
    await navigator.clipboard.writeText(get("commands").textContent);
    get("copy").textContent = "Copied";
  } catch {
    getSelection().selectAllChildren(get("commands"));
    get("copy").textContent = "Selected";
  }
  setTimeout(() => (get("copy").textContent = "Copy"), 1600);
};
readable(get("wall"));
readable(get("foot"));
paint();
new ResizeObserver(paint).observe(document.documentElement);
await Promise.all([machine(chat), chat.look()]);
