// A node with its class and its words. The page never builds markup from text
// that it was given.
export function item(name, className = "", text = "") {
  const node = document.createElement(name);
  if (className) node.className = className;
  node.textContent = text;
  return node;
}
