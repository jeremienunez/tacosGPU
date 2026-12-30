// One exchange on screen: the question, what the engine thinks apart, the
// answer with its last bytes in signs, a line when something kept it out of the
// conversation, and what can be done with it.
import { item } from "../nodes.mjs";
import { ARCHES } from "./loader.mjs";
import { form } from "./markdown.mjs";
import { columns, hem } from "./weaves.mjs";

const SECOND = 1000;
// Half the width of the three arches that wait for the first word.
const REACH = 160;
const arches = ARCHES.map((share) => {
  const r = REACH * share;
  return `<path d="M${REACH - r} ${REACH}a${r} ${r} 0 0 1 ${2 * r} 0"/>`;
}).join("");

function lead(turn, leads) {
  turn?.classList.toggle("last", leads);
  turn?.classList.toggle("past", !leads);
}

// The last question goes to the top of the log and stays there: its answer grows
// under it, and nothing scrolls by itself.
export function lift(log) {
  const [first, last] = [log.firstElementChild, log.lastElementChild];
  if (last) log.scrollTo({ top: last.offsetTop - first.offsetTop });
}

function button(act, name) {
  const node = item("button", "tool", name);
  node.type = "button";
  node.dataset.act = act;
  return node;
}

// A picture: a screen reader skips it.
function picture(name, className) {
  const node = item(name, className);
  node.setAttribute("aria-hidden", "true");
  return node;
}

export class Turn {
  constructor(question) {
    const log = document.getElementById("log");
    lead(log.lastElementChild, false);
    this.item = item("li", "turn last");
    this.thought = item("details", "thought");
    this.summary = item("summary");
    this.thinking = item("p");
    this.thought.append(this.summary, this.thinking);
    this.wait = item("p", "wait");
    const mini = picture("span", "mini");
    mini.innerHTML = `<svg viewBox="0 0 ${2 * REACH} ${REACH}">${arches}</svg>`;
    this.wait.append(mini, "Reading your question");
    this.words = item("div", "ans");
    // An arch at the end of the line that is being written.
    this.pen = item("i", "pen");
    this.signs = picture("div", "hem");
    this.after = item("div", "after");
    this.after.setAttribute("aria-live", "off");
    this.acts = item("p", "acts");
    this.copy = button("copy", "Copy");
    this.again = button("again", "Try again");
    this.acts.append(this.copy, this.again);
    this.note = item("p", "note");
    this.after.append(this.acts, this.note);
    for (const node of [this.thought, this.wait, this.words, this.signs, this.note, this.acts]) node.hidden = true;
    this.item.append(item("p", "ask", question), this.thought, this.wait, this.words, this.signs, this.after);
    log.append(this.item);
    this.across = columns(this.signs);
  }

  // The engine reads the question: nothing of the answer yet.
  read() {
    this.wait.hidden = false;
  }

  think(text, count, budget) {
    this.wait.hidden = true;
    this.thought.hidden = false;
    this.thought.open = true;
    this.summary.textContent = `Thinking, ${count} of ${budget} tokens`;
    this.thinking.textContent = text;
  }

  // The answer begins: the thought folds, one press away.
  fold(ms) {
    this.thought.open = false;
    this.summary.textContent = `Thought for ${(ms / SECOND).toFixed(1)} s`;
  }

  write(text, pen = this.pen) {
    this.wait.hidden = true;
    this.words.hidden = this.signs.hidden = !text;
    this.words.dataset.said = text;
    form(this.words, text, pen);
    this.signs.innerHTML = hem(text, this.across);
  }

  end(text, notes = []) {
    this.write(text, null);
    this.note.textContent = notes.filter(Boolean).join(", ");
    this.note.hidden = !this.note.textContent;
    this.acts.hidden = false;
    // An answer stopped before its first word has nothing to copy.
    this.copy.hidden = !text;
    // The sampler is greedy: a finished answer would come back word for word.
    this.again.hidden = true;
  }

  // The reader stopped it. Out of the context, its question can be asked again.
  stop(text) {
    this.end(text, ["Stopped, left out of the context"]);
    this.again.hidden = false;
  }

  // Take the exchange away. The one before leads again.
  remove() {
    this.item.remove();
    lead(document.getElementById("log").lastElementChild, true);
  }
}
