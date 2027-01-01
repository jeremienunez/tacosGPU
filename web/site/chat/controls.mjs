// The buttons, the keys and the field of the console, each tied to one act of
// the chat.
import { copy } from "../copy.mjs";
import { forget } from "./model.mjs";
import { shut } from "./menus.mjs";
import { size } from "../models.mjs";

const get = (id) => document.getElementById(id);

export function fill(text) {
  if (text !== get("message").value) get("message").value = text;
}

// What can be used in each state of the console. The first message can come
// before the model: it starts the download.
export function gates(name) {
  const open = ["empty", "ready"].includes(name);
  const held = [get("composer"), get("log")].some((node) => node.contains(document.activeElement));
  for (const id of ["send", "message", "model", "mode", "pick", "forget"]) get(id).disabled = !open;
  get("new").disabled = name !== "ready";
  get("get").disabled = name !== "empty";
  if (!open) shut();
  // A screen reader gets the answer once it is whole.
  get("log").setAttribute("aria-busy", String(name === "busy"));
  // What was in use closes while the engine works: the keyboard goes on from Stop.
  if (held && !open) get("stop").focus({ preventScroll: true });
}

// Under the box: what the next question costs, and what stays here.
export function tell({ engine, kept, talked, model }, name = get("console").dataset.state) {
  get("fact").textContent = ["loading", "opening"].includes(name) ? "Kept in this browser for next time, if it has room."
    : engine || kept ? "Nothing you type leaves this page." : `Your first question downloads ${size(model.bytes)}, once.`;
  get("message").placeholder = talked ? "Ask something else" : `Write to ${model.name}`;
}

// The answer is there, or the engine is ready. In full screen the keyboard goes
// back to the field. On a touch screen that would bring its own keyboard over the
// answer, and on the site it would leave the page the visitor went back to.
export function rest(full) {
  const at = document.activeElement;
  if (at && at !== document.body && at !== get("stop")) return;
  const writes = full && !matchMedia("(pointer: coarse)").matches;
  get(writes ? "message" : "arch").focus({ preventScroll: true });
}

function windows({ full }) {
  // Writing opens the full screen. Passing over the field with a key does not.
  get("message").onclick = get("message").oninput = get("open").onclick = () => full.open();
  get("back").onclick = () => full.leave();
  // Escape closes the menu first, then the full screen.
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && !event.isComposing && !shut(true)) full.leave();
  });
}

export function bind(chat) {
  windows(chat);
  get("model-tools").onclick = () => shut(true);
  get("get").onclick = () => chat.fetch();
  get("pick").onclick = () => get("file").click();
  get("file").onchange = () => {
    const [file] = get("file").files;
    get("file").value = "";
    if (file) chat.local(file);
  };
  get("forget").onclick = async () => {
    await forget(chat.model);
    chat.reset();
    await chat.look();
  };
  get("new").onclick = () => chat.fresh();
  get("stop").onclick = () => chat.stop?.abort();
  // The key that sent the message may still be down.
  get("stop").onkeydown = (event) => {
    if (event.repeat) event.preventDefault();
  };
  get("composer").onsubmit = (event) => {
    event.preventDefault();
    chat.send(get("message").value.trim());
  };
  get("message").onkeydown = (event) => {
    if (event.key !== "Enter" || event.shiftKey || event.isComposing) return;
    event.preventDefault();
    get("composer").requestSubmit();
  };
  get("ideas").onclick = ({ target }) => {
    if (target.tagName === "BUTTON") chat.send(target.textContent);
  };
  get("log").onclick = async ({ target }) => {
    const turn = target.closest(".turn");
    if (target.dataset.act === "copy") get("status").textContent = await copy(target, turn.querySelector(".ans"));
    // The same question, in a new exchange. What is in the field stays there.
    if (target.dataset.act === "again") chat.send(turn.querySelector(".ask").textContent, get("message").value);
  };
}
