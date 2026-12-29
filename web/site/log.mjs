// One turn on screen: the words, and a line of figures under them.
export function turn(who, text) {
  const log = document.getElementById("log");
  const item = document.createElement("li");
  item.className = who;
  const words = document.createElement("p");
  words.textContent = text;
  const note = document.createElement("small");
  item.append(words, note);
  log.append(item);
  log.scrollTop = log.scrollHeight;
  return { item, words, note };
}
