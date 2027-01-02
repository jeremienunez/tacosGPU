// The little Markdown that the model writes: paragraphs, lists, bold and the signs of a
// formula. All the rest stays text, as typed. An answer is formed while it is still half written.
import { item } from "../nodes.mjs";
import { plain } from "./maths.mjs";

const LINE = /^\s*(?:(\d+)[.)]|[-*•])\s+(.*)$/;
// Marks that hold a word on each side: 2**3 and 4**5 is a power, not bold.
const BOLD = /(?<![\w*])\*\*(?=\S)(.+?)(?<=\S)\*\*(?!\w)/;
const OPEN = /(^|\s)\*\*(?=\S)/g;

const pieces = (text) => plain(text).split(BOLD)
  .map((part, i) => ({ bold: i % 2 === 1, text: i % 2 ? part : part.replace(OPEN, "$1") }))
  .filter((part) => part.text);

// [{ name: "p" | "ol" | "ul", start?, lines: [[{ bold, text }]] }]
export function blocks(text) {
  const found = [];
  let gap = true;
  for (const line of text.split("\n")) {
    if (!line.trim()) {
      gap = true;
      continue;
    }
    const last = found.at(-1);
    const [, number, words] = line.match(LINE) ?? [];
    if (words !== undefined) {
      const name = number ? "ol" : "ul";
      // A blank line between two rows does not end their list.
      if (last?.name === name) last.lines.push(words);
      else found.push({ name, ...(number && { start: Number(number) }), lines: [words] });
    } else if (last?.name === "p" && !gap) last.lines[0] += `\n${line}`;
    else found.push({ name: "p", lines: [line] });
    gap = false;
  }
  return found.map((block) => ({ ...block, lines: block.lines.map(pieces) }));
}

function fill(node, parts) {
  node.append(...parts.map(({ bold, text }) => (bold ? item("b", "", text) : text)));
  return node;
}

// Put the text in the node. The pen, if any, ends its last line.
export function form(root, text, pen) {
  let end = root;
  root.replaceChildren(...blocks(text).map(({ name, start, lines }) => {
    if (name === "p") return (end = fill(item("p"), lines[0]));
    const list = item(name);
    if (start > 1) list.start = start;
    const rows = lines.map((line) => fill(item("li"), line));
    list.append(...rows);
    end = rows.at(-1);
    return list;
  }));
  if (pen) end.append(pen);
}
