// The buttons, the keys and the field of the console, each tied to one act of
// the chat.
import { copy } from "../copy.mjs";
import { forget } from "./model.mjs";
import { loom, warp } from "./weaves.mjs";

const get = (id) => document.getElementById(id);

// What is in the field, and the same in signs above it.
export function fill(text = get("message").value) {
  if (text !== get("message").value) get("message").value = text;
  get("loom").innerHTML = loom(text, warp(get("loom")));
}

// What can be used in each state of the console. The first message can come
// before the model: it starts the download.
export function gates(name) {
  const open = ["empty", "ready"].includes(name);
  const held = [get("composer"), get("log")].some((node) => node.contains(document.activeElement));
  for (const id of ["send", "message", "model", "pick", "forget"]) get(id).disabled = !open;
  get("new").disabled = name !== "ready";
  get("get").disabled = name !== "empty";
  // A screen reader gets the answer once it is whole.
  get("log").setAttribute("aria-busy", String(name === "busy"));
  // What was in use closes while the engine works: the keyboard goes on from Stop.
  if (held && !open) get("stop").focus({ preventScroll: true });
}

export function bind(chat) {
  get("get").onclick = () => chat.fetch();
  get("pick").onclick = () => get("file").click();
  get("file").onchange = () => {
    const [file] = get("file").files;
    get("file").value = "";
    if (file) chat.open(file);
  };
  get("forget").onclick = async () => {
    await forget();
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
  get("message").oninput = () => fill();
  get("ideas").onclick = ({ target }) => {
    if (target.tagName === "BUTTON") chat.send(target.textContent);
  };
  get("log").onclick = async ({ target }) => {
    const turn = target.closest(".turn");
    if (target.dataset.act === "copy") get("status").textContent = await copy(target, turn.querySelector(".ans"));
    // The same question, in a new exchange. What is in the field stays there.
    if (target.dataset.act === "again") chat.send(turn.querySelector(".ask").textContent, get("message").value);
  };
  fill();
}
