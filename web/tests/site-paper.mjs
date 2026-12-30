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
