// The two menus over the message box. Their rows are native radio buttons, so
// the keys, the names and the closed rows are those of the browser.
import { item } from "../nodes.mjs";

const all = [];

// Close the menu that is open. `back` gives the focus to its button. Says if
// there was one.
export function shut(back = false) {
  const open = all.find(({ panel }) => !panel.hidden);
  if (!open) return false;
  open.panel.hidden = true;
  open.button.setAttribute("aria-expanded", "false");
  if (back) open.button.focus({ preventScroll: true });
  return true;
}

// `opened` is told each time the menu opens.
export function menu(button, panel, opened) {
  if (!all.length) {
    document.addEventListener("pointerdown", ({ target }) => {
      if (!all.some((one) => one.panel.contains(target) || one.button.contains(target))) shut();
    });
  }
  all.push({ button, panel });
  button.onclick = () => {
    const opens = panel.hidden;
    shut();
    if (!opens) return;
    panel.hidden = false;
    button.setAttribute("aria-expanded", "true");
    panel.querySelector(":checked")?.focus({ preventScroll: true });
    opened?.();
  };
  panel.onkeydown = (event) => {
    if (event.key === "Enter" && event.target.type === "radio") shut(true);
  };
  // A press on a row is a choice. An arrow key only goes through them.
  panel.onclick = ({ target, detail }) => {
    const choice = target.closest(".opt");
    if (choice && detail && !choice.control.disabled) setTimeout(() => shut(true));
  };
  panel.onfocusout = ({ relatedTarget }) => {
    if (relatedTarget && !panel.contains(relatedTarget) && relatedTarget !== button) shut();
  };
}

// `opt` is a whole line with its reason, `cut` a short one among a few.
export function row(group, { id, name, why, size, closed, on }, kind = "opt") {
  const label = item("label", kind);
  const input = item("input", "hide");
  Object.assign(input, { type: "radio", name: group, value: id, disabled: Boolean(closed), checked: Boolean(on) });
  label.append(input, item("b", "", name));
  if (why) label.append(item("span", "", why));
  if (size) label.append(item("em", "", size));
  return label;
}
