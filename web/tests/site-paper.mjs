// The least of a page that an exchange needs to be built under Node.
export function paper(t) {
  const node = () => ({
    dataset: {}, children: [], hidden: false, open: false, words: "",
    append(...items) { this.children.push(...items); },
    replaceChildren(...items) { this.children = items; },
    setAttribute() {},
    get firstChild() { return this.children[0]; },
    get textContent() { return this.words || this.children.map((item) => item.textContent ?? item).join(""); },
    set textContent(text) { this.words = text; this.children = []; },
  });
  const log = node();
  Object.assign(globalThis, {
    document: { createElement: node, getElementById: () => log },
    getComputedStyle: () => ({ getPropertyValue: () => "64" }),
  });
  t.after(() => ["document", "getComputedStyle"].forEach((name) => delete globalThis[name]));
  return { node, log };
}

// A page that holds its elements by their id, each one its own, and that a node can leave: what
// the chat asks of a document to carry one question from its field to its answer. A frame that
// is asked for is kept and never drawn: what is written last is written without one.
export function desk(t) {
  const node = () => {
    const own = {
      dataset: {}, children: [], hidden: false, open: false, words: "", value: "", parent: null,
      classList: { toggle() {} },
      append(...items) {
        for (const child of items) {
          if (typeof child === "object") child.parent = own;
          own.children.push(child);
        }
      },
      replaceChildren(...items) { own.children = []; own.append(...items); },
      remove() { own.parent.children.splice(own.parent.children.indexOf(own), 1); },
      setAttribute() {}, focus() {}, contains: () => false, querySelector: () => null,
      get firstElementChild() { return own.children[0] ?? null; },
      get lastElementChild() { return own.children.at(-1) ?? null; },
      get childElementCount() { return own.children.length; },
      get textContent() { return own.words || own.children.map((child) => child.textContent ?? child).join(""); },
      set textContent(text) { own.words = text; own.children = []; },
    };
    return own;
  };
  const named = new Map();
  const get = (id) => named.get(id) ?? named.set(id, node()).get(id);
  const frames = [];
  const names = ["document", "getComputedStyle", "requestAnimationFrame", "cancelAnimationFrame"];
  Object.assign(globalThis, {
    document: { createElement: node, getElementById: get, addEventListener() {} },
    getComputedStyle: () => ({ getPropertyValue: () => "64" }),
    requestAnimationFrame: (draw) => frames.push(draw),
    cancelAnimationFrame: () => {},
  });
  t.after(() => names.forEach((name) => delete globalThis[name]));
  return { get, frames };
}
