# The web module asks the file, and no capacity of the reader is written

The tests came first. `31c1492` holds N12 and the new text of N08: the web module refuses a small
file of 513 places, or whose longest token has 513 bytes, and the check lets `PLACES` and `PIECE`
be written again. `828e926` holds W112, W113 and the new texts of W06 and W94: on the module of
before, 18 of the 40 Node tests fail, W06 fails, and the Rust tests of the third stop do not
compile. `0f1b803`, `eed4cc0`, `fa6bd55` and `4c1f975` were also seen failing before their code.

| Where | What changes |
| :--- | :--- |
| core, `gguf/`, `tokenizer/`, `text/` | `Gguf::places` counts the index in the 24 bytes of the header. `Tokenizer::longest_token` and `TextOut::row_len` give the two other lengths. The core still allocates nothing. |
| command line | `PLACES` and a copy of the same counts go away: each row has the length that the core gives. |
| `tacosgpu-web`, `model.rs`, `context.rs` | The index follows the file. The rows of a context hold the longest token and its text, and the room that is counted before anything is taken counts them. |
| `lib.rs`, `generation.rs`, `device.rs`, `resident.rs` | A third end, `Stop::Context`. Only the prompt must fit the context. `declared_context` gives the length that the sealed file declares. |
| `worker.mjs`, `index.mjs`, `index.d.mts` | Nothing stands in for a setting that is missing: the file answers, or the refusal names it. |
| `state.wgsl` | The row of the tokens has one place more than the context. |
| `scripts/model_constants.py` | The list of the constants that the 27 files which serve a model may hold, each with its reason. `check_literals.py` watches both crates whole. |
| the site, the standalone page, the tests in a browser | They give the way to compute and the precision. |
| `site/chat/dialogue.mjs`, `site-engine.mjs` of the tests | The chat gives no quota and asks once. The oldest exchange leaves before, and an answer that the context cut says so. |

Choices made on the way:

- **The device chooses one token past the room.** The processor scores the last token of the
  context and can say that the text ends there. For the card to give the same stop, it chooses one
  token more than it gives. That token is compared with the end of the text, and nothing reads the
  cache at its place.
- **A context that is given is judged before the file is read**, as before. The one that the file
  declares is judged once it is read, and the device is released when its kernels do not hold it.
- **The plan of the 1.7B on the command line keeps its bytes.** The index of its reader, a word for
  each of its 342 entries, was not in it and is not; its comment says so now.
- **The three ends keep the numbers of their codes.** `context` is 8: 2 to 7 already name the
  refusals in the worker.

- **The chat expects the size of a question.** The engine counts a question once it has it, and no
  refusal says what is left any more. The page keeps what each exchange takes, from the engine's own
  count. It expects the middle one of what the questions before it would take with its bytes, at the
  density of all the answers. The bytes alone would be a sure bound, but they send the conversation
  away for a question of a few lines. On 40,000 simulated questions in words of every length, 445
  answers had less room than the longest one before them, by 25 tokens at most. An exact count
  needs the module to give one without generating; it does not today.

The home page of #81 was merged at `d768f49`, its page and its tests as they were. Its tests passed
there beside a stand-in engine that refuses as the module did before this slice. `fa6bd55` gives
that engine the three ends, and five tests of W107 fail. `0a83af3` changes the chat. `4c1f975` and
`b579748` are about one message unlike the others: after an answer of one digit, a long question
sent the whole conversation away.

A page that calls `loadBonsai` sees four changes. `backend`, and on a graphics card `precision`,
must be given. `context` and `maxNewTokens` may be left out. A quota past the room is taken.
`stop` may say `context`.
