// One exchange on screen: the question, what the model thinks apart, the
// answer with its last bytes in signs, a line when something kept it out of the
// conversation, and what can be done with it.
import { item } from "../nodes.mjs";
import { form } from "./markdown.mjs";
import { pals } from "./pals.mjs";
import { columns, hem } from "./weaves.mjs";

const SECOND = 1000;
// As near as this to its last line, a thought is read at its end.
const NEAR = 24;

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
function picture(name, className, drawn = "") {
  const node = item(name, className);
  node.setAttribute("aria-hidden", "true");
  node.innerHTML = drawn;
  return node;
}

export class Turn {
  constructor(question) {
    const log = document.getElementById("log");
    lead(log.lastElementChild, false);
    this.item = item("li", "turn last");
    this.thought = item("details", "thought");
    this.summary = item("summary");
    this.busy = picture("span", "pals", pals("nu"));
    this.label = item("span");
    this.summary.append(this.busy, this.label);
    this.thinking = item("p");
    this.thought.append(this.summary, this.thinking);
    this.folded = false;
    this.drawer();
    this.wait = item("p", "wait");
    this.wait.append(picture("span", "pals", pals("nu")), "Reading your question");
    this.words = item("div", "ans");
    // A sign at the end of the line that is being written.
    this.pen = picture("i", "pen", pals("n"));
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

  // The thought is a drawer: closed until the reader opens it, and never taller than its share
  // of the screen. Open while the model thinks, it shows the last words, unless the reader
  // went up in it.
  drawer() {
    const { thought, thinking } = this;
    this.ends = true;
    thinking.onscroll = () => {
      this.ends = thinking.scrollHeight - thinking.scrollTop - thinking.clientHeight < NEAR;
    };
    thought.ontoggle = () => this.reveal();
  }

  // Opened, or when a keyboard takes the foot of the screen: the drawer comes back over the box.
  reveal() {
    if (!this.thought.open) return;
    this.follow();
    if (!this.busy.hidden) this.thought.scrollIntoView({ block: "nearest" });
  }

  follow() {
    if (this.ends && !this.busy.hidden) this.thinking.scrollTop = this.thinking.scrollHeight;
  }

  // The thought in its drawer, with its tokens and no total.
  think(text, count) {
    this.wait.hidden = true;
    this.thought.hidden = false;
    this.count = count;
    this.label.textContent = `Thinking, ${count} tokens`;
    this.thinking.textContent = text;
    this.follow();
  }

  // The answer begins: the drawer closes, one press away. Opened again, it starts at its start.
  fold(ms) {
    this.thinking.scrollTop = 0;
    this.folded = this.busy.hidden = true;
    this.thought.open = false;
    this.label.textContent = `Thought for ${(ms / SECOND).toFixed(1)} s`;
  }

  // An older exchange: its thought is folded, one press away.
  tuck() {
    this.thought.open = false;
  }

  // The thought once more, whole, when the answer is over.
  rewrite(text) {
    this.thinking.textContent = text;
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
    this.busy.hidden = true;
    // A thought that no answer followed: its drawer stays as the reader left it.
    if (!this.thought.hidden && !this.folded) this.label.textContent = `Thought, ${this.count} tokens`;
    this.note.textContent = notes.filter(Boolean).join(", ");
    this.note.hidden = !this.note.textContent;
    // Without an answer there is nothing to copy, and no row of actions.
    this.acts.hidden = this.copy.hidden = !text;
    // The sampler is greedy: a finished answer would come back word for word.
    this.again.hidden = true;
  }

  // The reader stopped it. Out of the context, its question can be asked again.
  stop(text) {
    const thinking = !this.thought.hidden && !this.folded;
    this.end(text, [`${thinking ? "Stopped while it was thinking" : "Stopped"}, left out of the context`]);
    this.acts.hidden = this.again.hidden = false;
  }

  // Take the exchange away. The one before leads again.
  remove() {
    this.item.remove();
    lead(document.getElementById("log").lastElementChild, true);
  }
}
