// One question of the chat: from the field to its answer on screen, or back to the field.
import { fill, rest } from "./controls.mjs";
import { notes } from "./dialogue.mjs";
import { say } from "./troubles.mjs";
import { Turn } from "./turn.mjs";
import { Writing } from "./writing.mjs";

const get = (id) => document.getElementById(id);

// `draft` is what stays in the field.
export async function ask(chat, text, draft = "") {
  if (!text) return;
  const state = () => get("console").dataset.state;
  if (!["empty", "ready"].includes(state())) return;
  fill(draft);
  chat.full.open();
  chat.talk(true);
  chat.turn?.tuck();
  const turn = (chat.turn = new Turn(text));
  chat.place();
  if (state() === "empty") await chat.fetch();
  if (state() !== "ready") return giveBack(chat, turn, draft || text);
  chat.trouble();
  chat.view.attach(turn);
  turn.read();
  chat.place();
  const stop = (chat.stop = new AbortController());
  const order = chat.reasoning.request(chat.can());
  const writing = new Writing(turn, chat.view, () => chat.state("busy"));
  chat.state("busy", chat.engine.model ? "Reading" : "Restarting the engine");
  let refused;
  try {
    const done = await chat.dialogue.ask(chat.engine, text, {
      ...writing.hooks(),
      signal: stop.signal,
      onReady: () => {
        writing.restart();
        chat.view.engine(chat.engine);
      },
    }, order);
    writing.settle(done.thinking);
    turn.end(done.text.trim(), notes(done));
  } catch (error) {
    if (error.code === "Cancelled") {
      writing.settle();
      turn.stop(writing.text.trim());
    } else {
      refused = true;
      chat.view.clear();
      giveBack(chat, turn, draft || text);
      chat.trouble(say(error, chat.model));
    }
  }
  writing.end(refused);
  chat.view.engine(chat.engine);
  chat.state("ready");
  rest(chat.full.on);
}

// Give the message back rather than lose it.
function giveBack(chat, turn, text) {
  turn.remove();
  chat.talk(get("log").childElementCount > 0);
  fill(text);
}
