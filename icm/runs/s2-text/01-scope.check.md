pass

Scope review, 2026-12-27: the slice is the next action named by the delivery record of
the [previous run](../s2-session/04-delivery.md) and the next open item of TG-005 in the [TODO](../../../TODO.md), which
gives it the requests of the owner's study. It serves NFR-03, NFR-09, ADR-004 and US-04
of the [PO](../../../docs/PO.md), and its request that the template of a model is locked. Its inputs
are in the repository, or in the pinned files and the pinned source of llama.cpp, read
the same day. Four tries were made with throwaway programs: what the pinned runtime
writes for 27 conversations, part by part and whole; that it accepts a small vocabulary
with the same template; that the engine's highest score after five prompts of the
reference run names each token that the reference run added.

No expected token is written here: the records will come from llama.cpp, through a
reference program, before any Rust code that writes a conversation.

Decisions taken here, open to the owner's correction:

- **The engine writes a layout; it does not run a template.** A template is a program,
  and running one needs an interpreter that the engine does not have and does not
  need for one model. What is written is held, conversation by conversation, against
  what llama.cpp writes when it runs the template of the file.
- **The template is recognised by its SHA-256, computed by the engine.** The value is
  the one that the model page already pins, so nothing new is pinned. The text itself
  stays out of the repository, as the files of the publisher do. A shorter fingerprint
  would be a few lines instead of about a hundred; it would also accept a file made on
  purpose to share it. The same function can later check a model file before it is
  loaded.
- **A caller may name the template itself.** The tests of the small vocabulary do: no
  file of the repository can hold the text. `ChatTemplate::read` is the way that reads
  a file and refuses; naming the template by hand states that the file stores it.
- **The text of a message is read with no marker at all.** The study asks for it. The
  pinned runtime has no such way for the six user-defined markers: where a person
  types `<think>` or `<tool_call>`, the engine gives ordinary tokens and the runtime
  gives the marker. The small record holds what the runtime gives when these markers
  are typed as control markers, which is the same reading; on the pinned file the
  difference is shown case by case.
- **The default of the pinned server is not followed.** By default it reads the whole
  text with every marker, so a person can type a turn of the system. The record holds
  that reading too, to show the difference.
- **An earlier answer is text as well.** It was written by the model, but it comes
  back through the application, and the engine cannot tell. An earlier answer in
  which the model wrote a marker is therefore not read again as the model wrote it.
- **Three conversations are refused rather than written as the template would.** An
  answer in the last place and an answer that holds `</think>` are written otherwise
  by the template, which moves or drops a part of the text. Writing them needs the
  thinking of an answer, which is out of scope.
- **A row of text that refused a part gives no text until it is emptied.** A text with
  a hole is worse than no text. The refusal names what the row would have needed for
  that part, not for the whole text, which the row cannot know.
- **Bytes that are no character come out as the replacement character.** A model may
  write any bytes, and the text out must go on. On the way in, the same bytes are
  refused: a person's text that is not UTF-8 is a fault of the application.
- **The text out is held against the standard library of Rust**, for every cut of a
  set of byte strings, and not against a record: the rule is the one of the Unicode
  standard, and the library is a writing of it that the crate did not make.
- **The scenarios are X01 to X10**, in a feature file of their own.
- **X10 costs about one minute more on each runner of the real-model workflow**, in
  release mode: 34 tokens through 28 blocks.

Risks seen:

- The reference program links the chat library of llama.cpp, a larger part of it than
  the two programs that exist. It builds on the development machine; the workflow
  will say for both runners.
- The record of the small vocabulary can only be written where the template is: the
  workflow fetches it, and the development machine has it. The usual CI holds the
  committed record, not the template.
- X10 holds that the highest score names a token. The reference run rounds to 8 bits
  and the engine does not: the scores are not the same. The margins measured are 4.4
  and 1.6; if another machine gave another order, the scenario would say so, and the
  comparison of scores is TG-006.
