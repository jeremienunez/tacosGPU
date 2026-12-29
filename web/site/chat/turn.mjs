// One exchange on screen: the question, the answer, and a line when something
// kept the answer out of the conversation.
const waiting = 3;

function item(name, className, text = "") {
  const node = document.createElement(name);
  node.className = className;
  node.textContent = text;
  return node;
}

export class Turn {
  constructor(question) {
    const log = document.getElementById("log");
    log.lastElementChild?.classList.replace("last", "past");
    this.item = item("li", "turn last");
    this.words = item("p", "ans");
    this.note = item("p", "note");
    // Three arches while the engine reads, one at the end of the line it writes.
    this.pen = item("i", "pen");
    this.wait = item("p", "wait");
    this.wait.append(...Array.from({ length: waiting }, () => item("i", "pen")));
    this.words.hidden = this.note.hidden = true;
    this.item.append(item("p", "ask", question), this.wait, this.words, this.note);
    log.append(this.item);
  }

  write(text) {
    this.wait.remove();
    this.words.hidden = false;
    this.words.textContent = text;
    this.words.append(this.pen);
  }

  end(text, notes = []) {
    this.wait.remove();
    this.words.hidden = !text;
    this.words.textContent = text;
    this.note.textContent = notes.filter(Boolean).join(", ");
    this.note.hidden = !this.note.textContent;
  }

  // Take the exchange away. The one before leads again.
  remove() {
    this.item.remove();
    document.getElementById("log").lastElementChild?.classList.replace("past", "last");
  }
}
