// Copy the words of a node, or what it was formed from (`data-said`), and say so on the button that was pressed. Where the
// browser gives no clipboard, the words are selected for the visitor to copy.
const SHOWN = 1600;
const names = new WeakMap();

export async function copy(button, node, { clipboard, selection } = { clipboard: navigator.clipboard, selection: getSelection() }) {
  // A second press can come while the button still says what happened.
  if (!names.has(button)) names.set(button, button.textContent);
  let done = "Copied";
  try {
    await clipboard.writeText(node.dataset?.said ?? node.textContent);
  } catch {
    selection.selectAllChildren(node);
    done = "Selected";
  }
  button.textContent = done;
  setTimeout(() => (button.textContent = names.get(button)), SHOWN);
  return done;
}
