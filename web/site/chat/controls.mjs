// The buttons and keys of the console, each tied to one act of the chat.
import { forget } from "./model.mjs";

const get = (id) => document.getElementById(id);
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
}
