# TG-005 delivery — a text through the model

Branch `feature/tg-005-text`, cut from `main` at `b84bf96`, proposed as
[pull request 29](https://github.com/jeremienunez/tacosGPU/pull/29) (#29). Not merged.

| Commit | Content |
|---|---|
| `c7e5216` | records of the merge of pull requests 28 and 27 |
| `b65b6d3` | scope of the slice |
| `344fd74` | `reference_chat`, a third reference program: llama.cpp runs the template of a file on conversations and cuts each part |
| `c89ecaa` | a script records the SHA-256 of fixed messages, from the `hashlib` of Python |
| `f6da839` | a script gives conversations to that program and keeps its answer: a small vocabulary made for conversations, and the two records |
| `28e7d24` | the workflows: both records written again, the fingerprints checked |
| `4aeab80` | one conversation more in both records, an earlier answer with new lines at its edges |
| `55e7e38` | four cases more in the test of the script, found by removing its controls |
| `82437e0` | a conversation written as the tokens of the model, in the core |
| `be30d18` | the parts of a text joined, and whole characters from tokens, in the core |
| `b2fe9bf` | scenarios X01 to X10 and their tests |
| `7543640` | X10 on the real file, in its workflow |
| `8c3392b` | the page of a text through the model and the status pages |
| `6ab2487` | implementation record |
| `ee21bd7` | validation record, and its link on the page |

The commit that adds this record carries its gate and the status updates below. It
changes no code, test, workflow or fixture, and `ee21bd7` changed none: the tested tree
is the one of `6ab2487`.

## Evidence

[Validation record](03-validation.md). On `6ab2487`:

- Scenarios X01 to X09 pass on x86-64, on native ARM64, as WASM32 under Node.js and with
  Rust 1.81, with each table of the classes of characters, in runs [52083212208](https://github.com/jeremienunez/tacosGPU/actions/runs/52083212208) and
  [52083339867](https://github.com/jeremienunez/tacosGPU/actions/runs/52083339867), six jobs each. The part of X06 that holds the size of a conversation runs
  where a count is 32 bits, so in the `wasm-test` job alone.
- llama.cpp, built at the pinned revision on x86-64 and on native ARM64, writes both
  records of the conversations again line for line, 374 and 356 lines, in
  [run 52083339744](https://github.com/jeremienunez/tacosGPU/actions/runs/52083339744). The test of the script runs there with the pinned template.
- X10 passes on the real pinned file on x86-64 and on native ARM64, in
  [run 52083339745](https://github.com/jeremienunez/tacosGPU/actions/runs/52083339745). Asked to run without the file, it fails. After the 33 tokens of the
  conversation the highest score names token 10331, `Blue`, 23.883062 ahead of
  19.453402; after it the end token, 18.836905 ahead of 17.215971: the same four
  numbers on both runners and in the local run.
- 72 deliberate faults in the Rust code: 71 caught, and one that changes nothing, a
  bound that no length reaches exactly. 45 in the scripts: 44 caught, and one that
  changes nothing. Four cases that the test of the script lacked were found that way
  and added in `55e7e38`.
- Locally: the Rust commands, with Rust 1.95 and 1.81, Clippy 1.95 and 1.100.1, natively
  and as WASM32, with each table, on the code before its last two changes, then what
  these touch on the code as committed; twelve script commands on the tree of `6ab2487`
  under Python 3.9.25 and 3.12.16. All ended as they must.

## Status updates

- [TODO](../../../TODO.md): the box of the sixth slice is ticked, with its evidence, and a line holds
  the owner's review of the pull request; the sampler and S01 are the next ones.
- [BDD matrix](../../../docs/BDD.md): rows X01 to X10, passed, with their runs, and a paragraph of
  evidence. 96 mapped tests, 12 planned, 108 in total. The line of the test layers says
  what X10 holds against the reference run, and that it compares no score.
- [Changelog](../../../CHANGELOG.md): a new entry on top.
- [Active item](../../active.md): the records of this run and the pull request.
- The [README](../../../README.md), the [context map](../../../CONTEXT.md), the [development notes](../../../docs/DEVELOPMENT.md) and the pages
  of the [tokenizer](../../../docs/TOKENIZER.md), of the [cache](../../../docs/SESSION.md) and of the [reference run](../../../docs/REFERENCE.md) came with the
  page of a text, in `8c3392b`.
- [The page](../../../docs/TEXT.md) gained, with the validation record, the lines that X10 prints, the
  times of one token on three machines and its link to the record.

## Open items

- **The owner's review of pull request 29 (#29)**, received on 2026-12-27 while the
  validation record was written. Four remarks of the third priority, none corrected on
  this branch:
  - a vocabulary that also holds a marker `<|im_end|>\n` loses the end of each turn:
    `write` cuts the markers of the template again with the text beside them, and the
    longest marker wins;
  - where a count is 32 bits, `write` passes on a working row that no row can be, for
    one piece of 76,695,845 letters, where `working_len` gives none;
  - `reference_chat.py` takes a file of the reference run where the tokens of a
    conversation are stated twice, and fails without a message on a line that is cut;
  - `reference_chat_answer.py` does not find a program named `./reference_chat`.

  They go to `correction/tg-005-text/pr-29`, cut from this branch, tests first, as a
  pull request into this branch.
- Decisions left to the owner, listed in the pull request:
  - the template is recognised by its SHA-256, and its layout was typed by hand from a
    reading of it. A new template is a new variant, with records of its own;
  - a caller may name the template without a file, `ChatTemplate::PinnedBonsai`: the
    tests of the small vocabulary need it, since no file of the repository can store
    the template;
  - the six user-defined markers typed by a person are text. The study asks for it, and
    it is not what llama.cpp does in either of its two ways;
  - an earlier answer of the model is text as well, so a marker that the model wrote is
    not given back as a marker;
  - a conversation is bounded by the row of its tokens, a quarter of `isize::MAX` bytes
    of text. The length that `RowTooShort` gives for a text is not held against
    `isize::MAX`;
  - a refusal of the tokenizer at work is passed on as `Tokenizer(TokenizerRefusal)`,
    where the scope named `WorkingTooShort`;
  - the eight tests of the real file are named by one line of each list of their
    workflow, `model*.rs`, to keep the file at 200 lines.
- Not covered: another template; a tool, a picture, thinking kept apart or an answer to
  continue; a token chosen by the engine, a loop that generates, and S01; an earlier
  turn kept in a cache; the distance of a score to the reference runtime; speed; a
  device. See the limits of the [validation record](03-validation.md#limits-of-this-evidence).
- Held as WASM32 alone: the bound of a conversation, and its place among the refusals.
- Still open from earlier slices: three lengths held against `usize` alone,
  `block_working_len`, `Tokenizer::working_len` and `Q1Matrix::byte_len`; the modules
  that the scripts of the real-model workflow import in chain, in neither of its lists
  of paths; the step that fetches the files of BitGPU waits seven seconds in all before
  it gives up; the licence of this project and of the records that derive from
  llama.cpp, from Unicode data and from the owner's study; which table of the classes
  is the default once both are measured on a device.

## Next action

Correct the four remarks of the review on `correction/tg-005-text/pr-29`: a test that
fails for each first, then the corrections as the review writes them, then a pull
request into `feature/tg-005-text`.
