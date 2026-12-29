// One exchange on screen: the question, the answer, the same answer in signs,
// a line when something kept it out of the conversation, and what can be done
// with it.
import { columns, frieze, hem, reading } from "./weaves.mjs";

function item(name, className, text = "") {
  const node = document.createElement(name);
  node.className = className;
  node.textContent = text;
  return node;
}

// The exchange that leads shows its last bytes. One that is over keeps a row.
function lead(turn, leads) {
  if (!turn) return;
  turn.classList.toggle("last", leads);
  turn.classList.toggle("past", !leads);
  const [signs, text] = [turn.querySelector(".frieze"), turn.querySelector(".ans").textContent];
  signs.innerHTML = text ? (leads ? frieze : hem)(text, columns(signs)) : "";
}

function button(act, name) {
  const node = item("button", "tool", name);
  node.type = "button";
  node.dataset.act = act;
  return node;
}

export class Turn {
  constructor(question) {
    const log = document.getElementById("log");
    lead(log.lastElementChild, false);
    this.question = question;
    this.item = item("li", "turn last");
    this.words = item("p", "ans");
    this.note = item("p", "note");
    // An arch at the end of the line that is being written.
    this.pen = item("i", "pen");
    // Pictures of the words above them: a screen reader skips them.
    this.signs = item("div", "frieze");
    this.signs.setAttribute("aria-hidden", "true");
    // For the last answer alone: box.css hides them once an exchange is over.
    this.acts = item("p", "acts");
    this.acts.setAttribute("aria-live", "off");
    this.copy = button("copy", "Copy");
    this.again = button("again", "Try again");
    this.acts.append(this.copy, this.again);
    this.words.hidden = this.note.hidden = this.acts.hidden = true;
    this.item.append(item("p", "ask", question), this.words, this.signs, this.note, this.acts);
    log.append(this.item);
    this.across = columns(this.signs);
  }

  // The engine reads: light passes over the signs of the question.
  read() {
    this.signs.innerHTML = reading(this.question, this.across);
    // The content policy refuses style attributes in markup: delays are set here.
    this.signs.querySelectorAll(".read").forEach((column, i) => column.style.setProperty("--i", i));
  }

  write(text) {
    this.words.hidden = false;
    this.words.textContent = text;
    this.words.append(this.pen);
    this.signs.innerHTML = frieze(text, this.across);
  }

  end(text, notes = []) {
    this.words.hidden = !text;
    this.words.textContent = text;
    this.signs.innerHTML = text ? frieze(text, this.across) : "";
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
