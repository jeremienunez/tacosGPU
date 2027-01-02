# TacosGPU — agent changelog and handoff

This is an append-only engineering journal (newest entry first), not a marketing
release log. It gives the next agent the delta, decisions, checks, limitations
and one actionable next step. [TODO](TODO.md) tracks work; [ICM](icm/CONTEXT.md)
tracks per-run artifacts and gate status; Git tracks diffs. Do not duplicate
full requirements or paste large logs here.

Workspace version: `0.1.0` (development; no release asserted).

## 2027-01-02 — TG-013 · Sixteen lanes for the hybrids on a phone, and the signs of a formula

- On `feature/tg-013-hybrid-lanes`, from `main`: [scope](icm/runs/s7-site-hybrids/01-scope.md#the-signs-of-a-formula),
  [what the phone gave](icm/runs/s7-site-hybrids/03-validation.md#the-9b-on-my-phone-in-4-bits).
- The 9B answers on my phone with its cache in `h4`. It was slower than in the night, so the page asks again for
  sixteen lanes for the 2B, the 4B and the 9B. The 1.7B keeps four there.
- The page shows × for `$\times$`, and the other signs of a formula on one line.
- Not known: whether the lanes were the cause. The heat of the phone was not read.
- Next: the same question to the 9B on that phone, once it is online.

## 2027-01-02 — TG-013 · The chat keeps the cache of a hybrid in 4 bits

- On `feature/tg-013-site-h4`, from the item below: [scope](icm/runs/s7-site-hybrids/01-scope.md#the-cache-of-a-hybrid-in-4-bits),
  [figures](icm/runs/s7-site-hybrids/02-implementation.md#the-cache-of-a-hybrid-in-4-bits),
  [checks](icm/runs/s7-site-hybrids/03-validation.md#the-cache-of-a-hybrid-in-4-bits).
- On a card, the 2B, the 4B and the 9B ask for `h4`. By the plan, the whole context of the 9B takes 4.73 GB with its
  tables, for 19.66 GB in `f32`. The 1.7B stays in `f32`.
- In Chrome, the real 2B talks on the page in `h4` on an Intel card, and the real 4B, 9B and 27B answer on an RTX.
- Not run: a phone.
- Next: the 9B in `h4` on a phone, once it is online.

## 2027-01-02 — TG-015 · The KV cache in 4 and in 2 bits, on a graphics card

- On `feature/tg-015-kv-card`, from the branch of the drawer: [scope](icm/runs/s7-kv-16-bits/01-scope.md#third-slice-the-same-pages-on-a-graphics-card),
  [changes](icm/runs/s7-kv-16-bits/02-implementation.md#third-slice-pages-on-a-graphics-card),
  [checks](icm/runs/s7-kv-16-bits/03-validation.md#third-slice-pages-on-a-graphics-card--2027-01-02).
- A hybrid file on a card takes `h4` or `h2` with the pages of the processor. `f32` keeps its plan, and the 1.7B
  takes `f32` alone.
- The pages are those of the processor on an NVIDIA card, and on an Intel card in Chrome. Read by batches on that Intel
  card, the native program alone differs in the last bits, as it does in `f32`.
- Not run: a published file with the native program.
- Next: the page asks for `h4`.

## 2027-01-02 — TG-013 · The page opens the 27B on a computer with a graphics card

- On `feature/tg-013-site-27b`: [scope](icm/runs/s7-site-hybrids/01-scope.md#the-27b-on-a-computer),
  [checks](icm/runs/s7-site-hybrids/03-validation.md#the-27b-on-a-computer).
- The positions in a file are counted on 64 bits on every machine: the file of the 27B passes 4 GiB.
- It stays closed on a phone and on a processor alone, and the menu says why.
- The real 27B answers in Chrome on an RTX 5070 Ti Laptop, from the file on the disk.
- Not run: its download by the page.
- Next: its cache in 4 bits.

## 2027-01-02 — TG-010 · The hosted checks in a folder of their own, and six corrections

- On `feature/tg-010-ci-folder`: [scope](icm/runs/s4-hosted-checks/01-scope.md), [what changed](icm/runs/s4-hosted-checks/02-implementation.md),
  [checks](icm/runs/s4-hosted-checks/03-validation.md).
- Each job calls a script of [ci/](ci/README.md), which runs at home too.
- A prompt without room on the card no longer closes the model of the page. A lost card is told by the native program.
- Not run: the loss of a real card has no test.
- Next: merge it after the four lanes.

## 2027-01-02 — TG-012 · Four lanes to a row on phones and ARM machines

- On `feature/tg-012-four-lanes`: [scope](icm/runs/s7-site-hybrids/01-scope.md#four-lanes-to-a-row),
  [checks](icm/runs/s7-site-hybrids/03-validation.md#four-lanes-to-a-row).
- The setting `lanes` takes 4 or 16 for a hybrid file, as it did for the 1.7B. The page asks for 4 on a phone and
  on an ARM machine, and for 16 elsewhere.
- The gain was measured on the 1.7B and the Adreno 840 alone.
- Both counts give the exact products on an Intel card, natively and in Chrome. Not run: the RTX, and a whole
  hybrid with four lanes.
- Found on the way: on that Intel card, a prompt read by batches does not leave the recurrent memory to the bit.
  It was so before this change.
- Next: a hybrid on a phone, once it is online.

## 2027-01-02 — TG-015 · The KV cache in 4 and in 2 bits, on the processor

- On `feature/tg-015-kv-pages`: [scope](icm/runs/s7-kv-16-bits/01-scope.md#second-slice-4-and-2-bits-without-a-file),
  [checks](icm/runs/s7-kv-16-bits/03-validation.md#second-slice-pages-of-4-and-of-2-bits--2027-01-02).
- `--kv-format h4` and `h2` keep the keys and values in pages of 128 tokens, for every admitted file, with no file of
  matrices. The whole context of the 9B takes 2.25 GB in `h4` and 1.18 GB in `h2`, for 17.18 GB in `f32`.
- `h4` is taken with its loss known: 98.29 % of the first choices on one text, under the 98.5 % of its trial. The quality
  of `h2` is not judged. The default stays `f32`, and the formats with matrices stay in the core.
- Not run: a real file in either format with the engine. The card and the page take `f32` alone.
- Next: `h4` on the graphics card, with the 9B first.

## 2027-01-02 — TG-013 · The thought waits in a drawer, n and u move while the model works

- On `feature/tg-013-site-drawer`: [scope](icm/runs/s7-site-hybrids/01-scope.md#the-thought-in-a-drawer),
  [checks](icm/runs/s7-site-hybrids/03-validation.md#the-thought-in-a-drawer).
- The thought of a model is closed until the visitor opens it. Open, it keeps to a third of the screen, follows
  its last words and stays over the box when a keyboard opens.
- The signs of the README replace the three arches that waited and the pen that wrote.
- Not run: a real phone, and the trial of the page with the real 2B.
- Next: see it on a phone once it is online.

## 2027-01-02 — TG-010 · The README shows, the documentation tells

- On `feature/tg-010-readme-short`: [scope](icm/runs/s4-readme-short/01-scope.md),
  [changes](icm/runs/s4-readme-short/02-implementation.md). Seven infographics replace the text of the
  opening and of six sections. Each one is followed by a line of links.
- What no page said is now in docs/: [Rust](docs/RUST.md), [path of a token](docs/ARCHITECTURE.md),
  [checks](docs/VALIDATION.md), and an [index](docs/README.md).
- The stage table of the Roadmap goes, with its facts: the progress bar draws the same points, live.
- Next: the owner merges pull request 106, which carries it.

## 2027-01-02 — TG-010 · The README says what runs today

- On `feature/tg-010-readme-progress`: [scope](icm/runs/s4-readme-progress/01-scope.md),
  [changes](icm/runs/s4-readme-progress/02-implementation.md). A section gives the five models,
  their files, their contexts and where each one runs, from the lists of the code.
- Quick start, Roadmap, Contributing and License rewritten. The points of each stage come from the backlog.
- Thirteen drawings: the models true to size, the wall of signs, the steps of the quick start, and a scene
  of the signs n and u before every other section. They dance, fight, hide, squeeze up, climb and bow.
- Next: the owner reads and merges the pull request, or asks for changes.

## 2027-01-02 — TG-013 · The home page reads a question by batches

- On `feature/tg-013-site-batches`: [scope](icm/runs/s7-site-hybrids/01-scope.md#a-prompt-read-by-batches),
  [checks](icm/runs/s7-site-hybrids/03-validation.md#a-prompt-read-by-batches).
- The chat gives `batch` for the 2B, the 4B and the 9B, 8 tokens at a time, where the browser has what it needs.
- Not proved: no real file was read by batches by this code, on any card. The owner chose to try it online. To
  go back, take `batch` out of `web/site/chat/engine.mjs`.
- The 9B opened and answered on the phone of the owner, on the page before this change.
- Next: the same question with and without batches, on a real card, then W76 to W78 in Chrome.

## 2027-01-01 — TG-013 · The home page offers the larger models on a phone

- On `feature/tg-013-site-phone`: [scope](icm/runs/s7-site-hybrids/01-scope.md#on-a-phone),
  [checks](icm/runs/s7-site-hybrids/03-validation.md#on-a-phone).
- The 2B, the 4B and the 9B were closed on every phone. They now follow the limits that the page reads, as
  on a computer, and the menu says that nobody checked them on a phone yet.
- No test was run on the desk computer; the hosted checks run them. No real phone was used.
- Next: the owner opens the 4B, then the 9B, on a phone, and what happened is written in the validation.

## 2027-01-01 — TG-013 · A graphics card can read a prompt by batches

- On `feature/tg-013-batch-reading`, which carries the two entries below too:
  [scope](icm/runs/s7-hybrid-engine/01-scope.md#reading-a-prompt-by-batches),
  [checks](icm/runs/s7-hybrid-engine/03-validation.md#reading-a-prompt-by-batches).
- The setting `batch` gives the most known tokens that go through a hybrid model together. Without it, nothing
  changes: no page gives it, since no measure chooses a value yet.
- On the software card of Vulkan, a small model read by batches leaves the bits of one token at a time. Not run in
  Chrome, on an NVIDIA card, nor with a real file. No speed is claimed.
- Next: these proofs in Chrome on a real card, then the measure.

## 2027-01-01 — TG-015 · The KV cache has a format: 32 bits, or 16

- On `feature/tg-015-kv-16-bits`:
  [record](icm/runs/s7-kv-16-bits/02-implementation.md), [formats](docs/KV_CACHE.md). The setting
  `kv-format` chooses how a session keeps its keys and values, on the processor, for both families.
  `f32` stays the default of the command line and changes no output. `f16` halves the cache.
- `f16` is offered, not proposed as the default: its trial, leaves K1 and K2, has not run. No speed was
  measured.
- A graphics card and the web module refuse `f16` by the name of the setting. Every request must give
  `kv-format`: the engine writes no value in its place.
- Next: the trial of 16 bits, then the kernels of the card read them.

## 2027-01-01 — TG-013 · The command line holds a conversation of several turns, and lets a model think

- On `feature/tg-013-conversation-command`, from the home page below:
  [checks](icm/runs/s7-hybrid-conversation/03-validation.md#the-command-line).
- `--chat` takes the hybrid files. `--turns` reads a whole conversation, one message a line, and
  `--think` asks for the thinking, which goes to stderr. [The guide](docs/CLI.md#hold-a-conversation-of-several-turns)
  has an example.
- A model without thinking refuses it by the name of the setting, before its weights are read.
- The command and a page give the same tokens for the same conversation, with the real 2B too.
- Next: the keys and values in 16 bits on a card.

## 2027-01-01 — TG-013 · The home page opens the 2B, the 4B and the 9B

- On `feature/tg-013-site-hybrids`, from the conversation below:
  [scope](icm/runs/s7-site-hybrids/01-scope.md), [checks](icm/runs/s7-site-hybrids/03-validation.md).
- On the graphics card of a computer, the menu opens the 2B, the 4B and the 9B beside the 1.7B. What a
  device cannot open stays listed, with the reason. Auto takes the 1.7B, which opens everywhere.
- The chat has the context that the file declares, 32,768 or 262,144 tokens, with no quota and no budget.
- Think first holds at every answer until the visitor takes it off. The thought is written apart.
- On a processor the keys and values now follow the text, as on a card: the 1.7B holds 258 MiB in the
  page after a short question, and 2.2 GiB before. `account.memory` gives the bytes of the module.
- Next: merge it, and the Pages workflow puts it online. Then the command line of the conversation.

## 2027-01-01 — TG-013 · The hybrid models hold a conversation, and think before they answer

- On `feature/tg-013-hybrid-conversation`, from `main`:
  [scope](icm/runs/s7-hybrid-conversation/01-scope.md),
  [checks](icm/runs/s7-hybrid-conversation/03-validation.md).
- The core knows the chat template of the 2B, 4B and 9B files and the one of the 27B, and writes the
  tokens of llama.cpp for both. [The guide](docs/TEXT.md#the-hybrid-files) says what each one does.
- In the web module, `think` asks for the thinking or refuses it. It opens at every answer while it is
  asked. Each token says its `part`, and a result has `thinking` beside `text`.
- A past answer always has these two fields. A tag such as `</think>` in an answer is text: it no longer
  closes the conversation of the 1.7B.
- Next: the home page opens the 2B, the 4B and the 9B, then the command line holds the same conversation.

## 2027-01-01 — TG-013 · The kernels that read a batch of tokens

- On `feature/tg-013-batch-kernels`, from `main`:
  [scope](icm/runs/s7-hybrid-engine/01-scope.md#the-kernels-that-read-a-batch),
  [checks](icm/runs/s7-hybrid-engine/03-validation.md#the-kernels-that-read-a-batch).
- Eight kernels take the rank of a token from the second axis of their groups, and five new ones are for a
  batch alone. Each gives the words of one token, on an NVIDIA card and on the software one.
- No plan calls them yet: no answer and no speed changes.
- Next: the plan of a batch, then what submits it.

## 2027-01-01 — TG-013 · The types of the web module are checked on every pull request

- On `correction/tg-013-kv-follows-text/pr-92`, from `main`:
  [what failed, and the check](icm/runs/s7-hybrid-engine/03-validation.md#corrected-after-the-merge).
- The example that uses the types still expected three ends of a generation, without `memory`. The
  module was right: nothing that runs changes.
- The check of the types was a command to run by hand. `npm test` of the offline page now begins with
  it, so the hosted checks run it. TypeScript is pinned beside the builder of that page; no page takes it.

## 2027-01-01 — TG-013 · The engine on a graphics card, without a browser

- On `feature/tg-013-native-card`, from the slice below:
  [scope](icm/runs/s7-native-gpu/01-scope.md#the-program),
  [checks](icm/runs/s7-native-gpu/03-validation.md#the-program).
- `crates/tacosgpu-native`, outside the workspace, builds the same command with a graphics card:
  the plan and the shaders of a page, through `wgpu` 31.0.1 on Vulkan. [The guide](docs/NATIVE_CARD.md)
  says how to build it and what it refuses. No other crate takes one from elsewhere.
- Every option keeps its meaning on a card. A missing, lost or too small card is refused by the name of
  the option, and the processor computes nothing in its place.
- [Its judge](crates/tacosgpu-native/tests/judge.rs) runs the proofs of a page, then the command beside
  the processor: W101, W102, W104 and L19 pass.
- The bench has an entry for it, `tacosgpu-pc-wgpu`. No speed was measured.
- A ternary file on a card takes `--activation int8`, which must be written: the default is `float`.
- Next: the formats of the keys and values.

## 2027-01-01 — TG-013 · A setting says what computes the tokens

- On `feature/tg-013-native-gpu`, from the slice below:
  [scope](icm/runs/s7-native-gpu/01-scope.md), [checks](icm/runs/s7-native-gpu/03-validation.md).
- `--backend cpu|gpu`, or `--set backend=gpu`. The command line says `cpu` in its
  [default configuration](crates/tacosgpu-cli/default.settings); the core says nothing.
- This program has no graphics card: it refuses `gpu` by the name of the setting, before a file is
  opened (W103). The processor never stands in for the card.
- A [check](scripts/check_dependencies.py) refuses a crate from elsewhere in any manifest or lock but
  those of `crates/tacosgpu-native`, which comes next.
- The recorded commands of the 1.7B file give what they gave. The validation gate is passed.
- Next: the program that has a graphics card.

## 2027-01-01 — TG-013 · The keys and values of a text take their places as it goes on

- On `feature/tg-013-kv-follows-text`, from
  [#91](https://github.com/jeremienunez/tacosGPU/pull/91), now in `main`:
  [scope](icm/runs/s7-hybrid-engine/01-scope.md#the-keys-and-values-that-follow-a-text),
  [checks](icm/runs/s7-hybrid-engine/03-validation.md#the-keys-and-values-that-follow-a-text).
- A model opens with the places of one token. A text takes those of its prompt, then twice as many
  each time, [up to the whole context](docs/WEBGPU.md#the-keys-and-values-that-follow-a-text). No
  kernel and no other buffer changes.
- A card without memory for the next token ends the answer with `stop: "memory"`. Its tokens are kept
  and the model stays open. A budget still counts the whole context.
- In Chrome on an NVIDIA card, the small models give the same scores to the bit as with all their
  places from the start (W109). The 1.7B holds 302,126,056 bytes after 143 tokens, where its context
  of 512 takes 360,846,312.
- Opened at the 262,144 tokens of their files, the 4B holds
  [1.24 GB instead of 18.39](research/hybrid/engine/KV-ROOM.md) for a short text, and the 9B 2.51
  instead of 19.66, with the tokens of CUDA on the four requests tried.
- The short trial of the bench and the hosted commands pass on this computer. ARM64 waits for the
  pull request. The validation gate is passed.
- Next: the same plan followed by a native program on a card.

## 2027-01-01 — TG-013 · The same code follows the plan of a model on a card

- On `feature/tg-013-card-executor`, from
  [#90](https://github.com/jeremienunez/tacosGPU/pull/90), now in `main`:
  [scope](icm/runs/s7-hybrid-engine/01-scope.md#the-kernels-and-the-page),
  [checks](icm/runs/s7-hybrid-engine/03-validation.md#the-kernels-and-the-page).
- `tacosgpu-gpu` [follows the plan](docs/WEBGPU.md#a-plan-followed-on-a-card): it lays the file on
  the card as it comes, runs the tokens and decides where a text stops.
- The web module of a card takes every published file, reads it by pieces and proves it before the
  first token. It takes any context that the card holds. `precision` and `gpuBudgetBytes` give way
  to [settings by their names](docs/WEBGPU_GENERATION.md). The pages open the 1.7B alone, at 512
  tokens.
- The processor stands in only where there is no usable card. A refusal of the plan or of the card
  is told with its reason.
- In Chrome on an NVIDIA card, the 9B gives 56 of 56 recorded requests like CUDA, and the 4B 52,
  with [two near ties and two gaps over the threshold](research/hybrid/engine/EXECUTOR.md), whose
  cause is not proved. The 27B is refused as `ModelTooLarge`.
- The short trial of the bench passes on the card and on the processor. So do the hosted commands,
  run on this computer. ARM64 waits for the pull request.
- Open: those two gaps, left to the owner, and the keys and values that follow a text (W108).
- Next: that growth, in the third slice.

## 2027-01-01 — TG-010 · The README says what main does today

- On `feature/tg-010-readme-hybrid-files` from `1b22fee`, on the owner's request. No code of the
  engine changes. Corrected: the files that the command line takes and the scope of the hybrid
  mobile lab, both false since #68; the context and the quota that the model file gives, the memory
  of a context and the end on `ContextFull`, since #84; the number of CLI tests.
- **Figures.** Five [facts](docs/README_FACTS.md) are added: the F32 cache of a full 1.7B context,
  and the probe of the KV cache of #82, on the owner's word. It is told as a
  [study](research/horizonkv/RESULTS.fr.md) at 512 positions that changes nothing in the engine.
  No speed is added: the race, the table of the OnePlus and the drawings are unchanged, and the
  figures of the hybrid engine wait for its final measurement.
- Checked: `readme_facts.py`, `test_readme.py`, the checks of layout, ICM and BDD, the banners
  under Node, and the example on the 2B file, which prints ` 12, 14,`. Not run here: the tests of
  the site, which need its build. Next: the final measurement of the GPU engine, then its figures in the README.

## 2027-01-01 — TG-013 · What a model asks of a graphics card is counted from its file

- On `feature/tg-013-execution-plan`, which starts from the branch of
  [#87](https://github.com/jeremienunez/tacosGPU/pull/87), now in `main`:
  [scope](icm/runs/s7-hybrid-engine/01-scope.md),
  [implementation](icm/runs/s7-hybrid-engine/02-implementation.md),
  [checks](icm/runs/s7-hybrid-engine/03-validation.md).
- **The plan of a whole model.** From a configuration, the settings and the limits of a card,
  `tacosgpu-gpu` counts every buffer, every kernel with its constants, every call and what it is
  given, and each limit to ask of the card. The 1.7B and the hybrid files go through the same plan,
  at any context up to the one that the file declares (W97 and W117 to W131).
- **A refusal comes before anything is created**, and says what to change: the setting, the
  dimension of the file, or the limit of the card with the buffer or the kernel that needs it. No
  smaller context takes the place of the one asked for. A budget is held to the byte, on 64 bits.
- **No kernel belongs to a model.** Each one computes the rows that it is given, and the norm and
  the choice of a token serve both families. [The guide](docs/WEBGPU.md#how-it-is-built-and-where-to-add)
  says which kernels a format of weights calls, and what another model, format or block asks for.
- **Thirteen shaders**, from the prototype of the hybrid files, stand in
  `crates/tacosgpu-gpu/kernels`, every dimension left open. The plan and their text are checked
  against each other. No page and no program runs them yet, and the 1.7B still opens at 512 tokens
  on a card.
- `check_literals.py` watches the crate and its shaders: a number outside a named constant fails,
  and so does a constant without its reason in `scripts/model_constants.py`.
- On an NVIDIA card, a native program kept outside the repository ran these shaders with the
  executor of the next slice. The real 2B, 4B and 9B files chose 48 tokens of 48 like their
  reference after a prompt of 600, and the 1.7B 4 of 4 after 2,593. No browser ran them.
- Open: how the keys and values follow a text (W108) is decided apart. The page reads the constants
  of `resident.rs` until the next slice. 28 planted faults pass the tests, 26 of them in numbers of
  the shaders: the [record](icm/runs/s7-hybrid-engine/03-validation.md#left-open) lists them.
- Next: the code that follows the plan on a card, with the five shaders that only the 1.7B calls,
  then the page that uses it.

## 2027-01-01 — TG-015 · The rule of a KV cache is corrected before its first run

- Inspection of [#82](https://github.com/jeremienunez/tacosGPU/pull/82), on
  `correction/tg-015-kv-threshold/pr-82` from `17d7a85`:
  [list](icm/runs/s7-kv-threshold/01-scope.md#correction-before-the-first-run). The programs of the
  card did not compile, and the page and its judge did not ask the same of a cache. No condition had
  run on the texts of the study, and the thresholds kept their values:
  [what changed](research/kv-threshold/criteria.md#changed-before-the-first-run).
- A second reading gave the loss the exception that the agreement had: where the 8-bit activations
  lose more than 0.002, a cache may lose as much as they do. A cache proposed as a default has no
  exception.
- The bounds are further out, a lost number no longer refuses a cache that loses as few as the 8-bit
  activations, and the second stage reads each long text by itself from 8,192 on. The two long texts
  are cut and their hashes recorded. `control.py` and `pairs.py` give the two readings that the page
  promised.
- The tree keeps its 73 verdicts; four of its leaves repeat the new words of the rule. Nothing changes
  in the engine. Next: the control, then the yardsticks on the graphics card.

## 2027-01-01 — TG-015 · The threshold of a KV cache is written, and the HorizonKV probe has run

- On `feature/tg-015-kv-threshold` from `6ac0dc3`:
  [record](icm/runs/s7-kv-threshold/02-implementation.md). The
  [rule](research/kv-threshold/criteria.md) of an acceptable cache is committed before any shorter
  cache runs on 8,192 positions: no verdict of it exists yet, and leaves K1 to K8 are untested.
- The [HorizonKV probe](research/horizonkv/RESULTS.fr.md) ran on the real weights of the 1.7B at 512
  positions, with its two controls found again. On 8 bits, one scale for each channel and page
  holds both thresholds and loses 24 to 30 times less than the cache of the edge study. No form on
  3, 4 or 6 bits holds them.
- The tree reads it: M7 is refuted, M8 stands, and M4 goes from contested to refuted on a second
  pair of texts. 73 leaves: 21 refuted, 5 contested, 27 standing, 20 untested.
- Nothing changes in the engine. Next: the yardsticks on the graphics card, then the eleven caches.

## 2027-01-01 — TG-013 · A gain adds up only the rounds that ran the same

- Correction of [#83](https://github.com/jeremienunez/tacosGPU/pull/83) after an inspection, on
  `correction/tg-013-campaign-rules/pr-83` from `7f2004f`:
  [record](icm/runs/s7-competitor-baseline/02-implementation.md#correction-after-the-inspection-of-pull-request-83).
- A change of the engine between two launches mixed its rounds with the older ones, and the line could
  announce a gain that nobody measured. A pair is now read by what its two sides ran: version, files,
  settings and sizes. A format of cache that no output proves makes it inconclusive.
- Free memory on the phone is written and refuses nothing (E42, E46): the engine refuses by itself. The
  setting `memory_margin_bytes` is gone, and a campaign file that still gives it is refused.
- The bench does not run both sides in one worker, which leaf B3 also asks: the pages now say so.
- Next: the 16-bit cache of our engine, which also has to print its format and receive it in a page.

## 2027-01-01 — TG-013 · The points of load and the rules of the next campaign

- On `feature/tg-013-campaign-rules` from `6ac0dc3`:
  [record](icm/runs/s7-competitor-baseline/02-implementation.md#second-slice--the-points-of-load-and-the-rules-of-a-campaign),
  [rules](research/hybrid/bench/README.md#the-rules-it-applies). The bench ran no campaign, and
  nothing here is a result.
- Four points of load fall on the graphics processors alone (E45). A point that does not fit an
  engine or the memory leaves its line, with the reason (E46). The 27B is measured through
  llama.cpp on the desk computer, never on the phone (E47). Each line says the format of its KV
  cache and names our line in the same format (E48). A gain needs a pair planned in advance, three
  whole rounds in an order that alternates and a gap of 2 % (E49).
- The phone starts a series on its thermal status alone: no threshold of temperature is left (E10).
- The two programs that measure our command line no longer hold a context to 2,048.
- Next: the 16-bit cache of our engine in the entries of the campaign, then the corrected bench on
  the phone, before any campaign.

## 2027-01-01 — TG-013 · The web module answers from the file, and no capacity is written

- On `feature/tg-013-file-capacities`, stacked on `feature/tg-013-default-config`:
  [scope](icm/runs/s7-file-capacities/01-scope.md),
  [implementation](icm/runs/s7-file-capacities/02-implementation.md),
  [checks](icm/runs/s7-file-capacities/03-validation.md).
- **The API of the web module changes.** `loadBonsai` asks for `backend`, and on a graphics card
  for `precision` beside `gpuBudgetBytes`: a missing one is refused by its name. `context` and
  `maxNewTokens` may be left out: the context is then the one that the file declares, and the text
  goes to its end or to that of the context. A quota past the room is taken, and `stop` has a third
  answer, `context`. Only a prompt that is too long is refused (W06, W94, W112, W113).
- **No path of a browser holds the 32,768 tokens of the 1.7B file yet**: a graphics card holds 512,
  and the processor 9,359 in 32-bit WebAssembly. Without a context, the creation of the module is
  refused with that reason, and no smaller context is taken.
- **The capacities of the reader.** `PLACES` and `PIECE`, written at 512, are gone. The places of
  the directory and the bytes of the longest token are counted in the file, on the command line and
  in the web module (N12). `check_literals.py` watches both crates whole: each constant that holds
  a number has its reason in `scripts/model_constants.py` (N08).
- The site, the standalone page, the bench and the tests in a browser give what the module asks for.
- **The home page of [#81](https://github.com/jeremienunez/tacosGPU/pull/81) is in this branch**,
  and goes into `main` first. Its chat found the room of an answer by asking for less at each
  refusal, which the module no longer gives. It now gives no quota, asks once, and lets the oldest
  exchange leave before it asks. A cut is said with the number of tokens (W107).
- Next: count the plan of the graphics card from the model file, for any context, in
  `crates/tacosgpu-gpu`.

## 2027-01-01 — TG-013 · The model file gives the context and the generation

- On `feature/tg-013-default-config` from `6ac0dc3`: [scope](icm/runs/s7-default-config/01-scope.md),
  [implementation](icm/runs/s7-default-config/02-implementation.md),
  [checks](icm/runs/s7-default-config/03-validation.md). The owner's rule: no default in the
  engine, and the context, the generation and the KV cache are those of the GGUF file.
- **Command line.** Without `--context`, the context is the length that the file declares:
  32,768 tokens for the 1.7B, 262,144 for the hybrid files. Without `--max-new-tokens`, the
  generation goes to the end of the text or of that context. What no model file says, the
  activation rule of a hybrid file and its group, stands in `default.settings`. The trace says
  who gave each value (N09, N10, N11, N13).
- **Memory.** The room of the whole context is asked for at once and its memory is taken as the
  text fills it (M16). A context that the budget or the machine does not hold is refused with the
  reason, and no smaller one is taken. Limit: a system that granted more than it has may still
  stop the program on the way.
- **A default changes.** A hybrid file without `--threads` takes every thread of the machine; it
  took four at most. The tokens are the same at every count. No measurement says which count is
  the fastest. The 1.7B file keeps its own rule: up to four on ARM64, one elsewhere.
- **Rust callers.** On a hybrid file, a request gives the activation rule and its group or is
  refused by their name. `Limits` has one more field, `hybrid`; `Standing::Count` and
  `Standing::Choice` are gone.
- `check_literals.py` refuses a default written beside the name of a setting anywhere else. It
  lists the 10 that the web module, the card, the site and the standalone page still hold, with
  the slice that removes each.
- Next: on `feature/tg-013-file-capacities`, count the places of the directory and the longest
  piece of the vocabulary in the file, in place of `PLACES` and `PIECE`, and let the web module
  answer from the file as the command line does.

## 2027-01-01 — TG-010 · The home page says what each file of the engine is

- The owner looked at the page online and asked for the other models, and for the generation, the
  memory and the KV cache as they are. Then: nothing is typed, the GGUF file says it. On
  `feature/tg-010-site-models` from `6ac0dc3`, no line of the web module or of a crate,
  [record](icm/runs/s4-home-page-models/04-delivery.md).
- **Models.** The 2B enters the list. The 1.7B runs in the page. The 2B, 4B, 9B and 27B are
  "command line only, for now" and stay closed there (W105).
- **Figures.** The build reads the records written from the headers of the files and gives the page
  one data file, which is not in Git. The sentences, the picture of the plan and the memory of the
  processor path follow it. The test reads the records another way and asks the engine of the page
  for its plan (W106). The figures of the desktop study, computed by other kernels, leave the page.
  A record that changes alone now starts the workflows that test the page and put it online.
- **Generation.** Our quota of 128 tokens is gone. An answer runs to the end of its text or of the
  context, and a cut says how far from the end it was. The oldest exchange leaves when the room
  would cut an answer as long as those of the conversation. So does an answer that the context cut,
  when there is no room for another as long: kept, it left 9 tokens to the next one (W107).
- The chat still holds the context of the WebGPU kernels, and the page says so beside what the file
  allows. [The places that change](icm/runs/s4-home-page-models/02-implementation.md#when-the-chat-takes-the-context-of-the-open-file)
  once the kernels hold more are listed.
- Checked: 57 tests under Node, 20 changes made on purpose that each fail, the whole visit in Chrome
  with the model that the page downloads, and the same real questions on the processor and on an
  NVIDIA card. The hosted checks of [#81](https://github.com/jeremienunez/tacosGPU/pull/81) pass.
  No physical phone.
- Open: a refusal of the engine gives no count of the prompt, so the page finds the room that is left
  by asking for less each time. On the processor the engine reads the whole conversation again for
  each question: after a long answer, the next first word waits for it.
- Next: the owner's review of the page, then the context of the open file in the chat, after the
  kernels.

## 2027-01-01 — TG-015, TG-016 · A compressed KV cache judged on the hybrids, and packets on the phone

- Research only, on `feature/tg-015-kv-bit-planes`: the engine is unchanged.
- The owner kept two cache modes: 4 bits, comfortable, and 2 bits, aggressive. On the 9B, 4 bits answers
  like the original (12 facts of 13, 10 turns of 10) and 2 bits misses one turn of 10
  ([results](research/kv-bit-planes/HYBRIDES.fr.md)). At 262,144 positions only 6/5 bits is judged: 99.80 % on one text.
- On a OnePlus 15 in Chrome, the 4B reads 134 tok/s by packets of 32 tokens instead of 44, and writes 39 instead of
  30, one pass each ([results](research/phone-chrome/RESULTS.fr.md)). Chrome gives no access to the NPU.
- The owner stopped the trials. Not judged: 4 and 2 bits at the full context, the 27B, any speed of a compressed cache.
- Next: his approval of the decisions of this study, kept outside the repository, then a new plan.

## 2026-12-31 — TG-017 · Check the observations behind conjectures

- Follow-up to [#79](https://github.com/jeremienunez/tacosGPU/pull/79) for the feature of
  [#73](https://github.com/jeremienunez/tacosGPU/pull/73), on `correction/tg-013-web-context/pr-73-04`
  from `047d0a6`. Tests `0d5a0e2`, corrections `8184352`, `eff58c3`, `94537e9`.
- X1 requires output digests, W3 requires both engines in every measured round, and the review
  of X3 expires when the number of discrepancies changes. M4 needs its baseline. X3b accepts
  complete agreement. [Local checks](icm/runs/s7-conjecture-inputs/03-validation.md) passed.
- The 65 verdicts and the measurements are unchanged. The next scientific decision is the
  owner's reading of the eight revised statements in the [tree](research/conjectures/ARBRE.fr.md).

## 2026-12-31 — TG-013, TG-017 · The review of pull requests 72 to 74 is corrected

- The owner asked for every finding of the review of 2026-12-31 to be corrected, and for the
  corrections to be merged into `feature/tg-013-web-context`, the branch of pull request 73. Each
  one has its tests first, seen failing, but for the LiteRT-LM launcher: it has no test in the
  repository, and ThreadSanitizer shows its race before the correction and none after.
- **Page**, pull request 76, [record](icm/runs/s7-request-capacity/03-validation.md): the worker
  gives the page the bytes that the engine counted for the context. A request that cannot fit is
  refused before it is copied or sent (W99, W100).
- **Command line**, pull request 77, [record](icm/runs/s7-budget-before-opening/03-validation.md):
  a budget smaller than the 1.7B file and its probe byte is refused and the file is never opened;
  one read of its directory serves the bound of the context and the plan (M14, M15).
- **Bench**, pull request 78, [record](icm/runs/s7-competitor-baseline/02-implementation.md#correction-after-the-review-of-pull-request-72):
  the removal deletes only what the installer listed (E44); a series is tied to the versions and
  the SHA-256 of its files (E19); each pass keeps the backend that it proves (E30); a thread trial
  launched again loses nothing (E32); the table of a launch carries its control (E33); the
  LiteRT-LM launcher no longer reads across threads without synchronization.
- **Conjectures**, pull request 79, [record](icm/runs/s7-conjecture-evidence/03-validation.md):
  a check says only what it read; each leaf declares what it must cover and the kind of its
  evidence. Missing data leave it untested, and the repeats of one session contest without refuting
  (CJ08, CJ09). A parent is read again after a child set aside was contradicted: eight sentences
  are corrected, the one of the root among them (CJ07). Every check is run on changed data (CJ10).
  N6 goes from refuted to contested and M9 from standing to untested: 19 refuted, 6 contested, 26
  standing, 14 untested. The root stays contested.
- The short trials of the desk computer are made again with the corrected bench:
  the 14 series that the campaign file gives to it, each on the backend asked. Name the record of
  provenance by its real path: through a symbolic link, the server of llama.cpp does not start.
  The trials of the phone and the choices of threads made before no longer count.
- The gate of the tree of conjectures is passed: the hosted runners and the WASM jobs that it
  waited for ran after the merge of pull request 72. The gate of the bench stays failed: no
  campaign has run to its end.
- Open: the removal of the bench checked on the real phone, after one `engines.install` that lists
  what is there; the short trials of the phone; the choices of threads; the owner's reading of the
  eight sentences of the tree that were corrected, the one of the root among them.
- Next: the owner merges pull request 73 into `main`. Then the default configuration of the command
  line, the only place where he wants defaults.

## 2026-12-31 — TG-013 · The two corrections of the web module are in its feature branch

- On the owner's word, pull request 74 is merged into `feature/tg-013-web-context` as
  `5f64121` and pull request 75 as `9a84033`. Pull request 75 had passed its 17 hosted
  checks at `0276a07`.
- The merged tree is the tree of `0276a07`, file for file: the checks of the desk computer
  hold for it. The validations of pull request 73 ran again on the result: 17 hosted checks
  passed at `9a84033`, ARM64 included, the publication skipped.
- The validation gate of `s7-model-values` is passed for its two slices. Still outside it:
  a phone, Firefox and Safari, a browser that ships without JSPI, a generation in a context
  past 1,024 tokens.
- The seven other findings of the review of 2026-12-31 are open. Do not run the removal of
  the bench on the phone before its correction.
- Next: the owner decides the merge of pull request 73 into `main`.

## 2026-12-31 — TG-013 · The WebGPU variant refuses another context before any fallback

- Second correction of pull request 73, on `correction/tg-013-web-context/pr-73-02` from
  `8a4aad6`. A review of pull requests 72 to 74 found a fault of the slice that the first
  correction kept: asked for WebGPU by name where JSPI is missing, the worker let the
  processor stand in at the context asked, 1,024 for example. W96 forbids any stand-in; the
  record had listed that behaviour among its known limits.
- W96 keeps its ID and gains one clause: the refusal comes before every reason to fall back.
  The two binaries of the processor export `device_admits`, which answers from the rule of
  the device, and the worker asks it before the processor stands in. Another context is
  refused with `UnsupportedContext` and the name of the setting, before the file is read;
  at the context of the kernels the fallback stays, with its reason.
- Tests first, seen failing on the code of the first correction: without JSPI, then without
  the files of the device. In Chrome, with a worker whose runtime has no JSPI: the build of
  before gives `ready`, `simd`, `NoJSPI` at 1,024, the corrected one refuses it and still
  falls back at 512.
- Kept as a limit: to refuse without JSPI, the worker fetches one binary of the processor,
  145 kB, and asks it. The file of the model is not read and nothing is created.
- The other findings of that review are not in this correction: the page still encodes a
  whole request before its size is checked, and the bench and the command line have five
  faults to plan before the next campaign. Do not run the removal of the bench on the phone
  before its correction: it can delete files that the bench did not install.
- Next: merged into the feature with the first correction, the validations of pull request
  73 run again; the owner then decides its merge into `main`.

## 2026-12-31 — TG-013 · The web module writes no default

- Correction of pull request 73, on `correction/tg-013-web-context/pr-73` from `4826abd`. The
  slice had named two defaults in the web crate, 512 tokens and a quota of 128. The owner
  refused them: no value is written anywhere, and a default belongs to a configuration of
  the command line.
- `loadBonsai(file, { context })` and `generate(prompt, { maxNewTokens })` now require both,
  on every backend, as the table of the settings does. A missing one is refused by its name
  (`error.setting`) before a worker exists; the worker refuses a missing context before it
  fetches anything. W94 keeps its ID and is reworded; its tests were seen failing on the
  code of the pull request.
- The site and the standalone page give their own context and quota, 512 and 128 as before.
  Five scripts of `research/prefill`, outside the files of the slice, gain one argument.
- Still written, and where: the identity of the admitted file (its length and SHA-256), the
  capacities `PLACES` and `PIECE` of the reader, the header of a record, and the constants
  of the WebGPU kernels, which the GPU slices replace by a plan computed from the file.
- Checked on the desk computer, in Chrome and on its NVIDIA card, and by the short trial of
  the bench with the corrected build. Pull request 73 passed its hosted checks at `4826abd`,
  and pull request 74, the correction, at `d86efb3`. The validation gate of the slice stays
  failed until the correction is merged and the validations of pull request 73 run again.
- Next: the owner reviews the correction; merged into the feature, the validations of pull
  request 73 run again. The command line has no default configuration yet: a slice to plan.

## 2026-12-31 — TG-013 · The web module takes its context when it is created

- `loadBonsai(file, { context })` chooses the context once: 512 when none is given, else any
  length from 1 to the one that the file declares. The module returned says the context that
  it took. [Scope](icm/runs/s7-model-values/01-scope.md#the-web-module),
  [implementation](icm/runs/s7-model-values/02-implementation.md#the-web-module) and
  [validation](icm/runs/s7-model-values/03-validation.md#the-web-module) are the second slice
  of the run of the command line.
- The owner refused a first version that kept three bounds of ours: the ceiling of 512 MiB on
  the memory of the module, the 65,536 bytes of a request, the 80 messages of a conversation.
  None is written now. A request is bounded by what its context can hold, counted from the
  file as the command line counts it.
- What is left is the machine. In 32-bit WebAssembly one row holds less than 2 GiB: on the
  pinned file a module is created up to 9,359 tokens, and the 32,768 of the file are refused
  by the memory, by the name of the setting. The WebGPU variant holds the 512 tokens of its
  kernels and refuses any other context: its plan computed from the file is the work of the
  GPU slices.
- A fault of this slice was found by the short trial of the bench and by no test of the
  repository: the worker entered the module of the device while it was suspended, and every
  WebGPU generation failed. A test without a device now holds it. Nothing was pushed with
  the fault.
- The entry `tacosgpu-web` of the bench gives the context of the point to the module.
- Checked on the desk computer, in Chrome and on its NVIDIA card. Pull request 72 passed its
  22 hosted checks, ARM64 included, and is merged: the pages that said otherwise are
  corrected. `feature/tg-013-web-context` is local, so its hosted runners have not run and
  the validation gate of the slice stays failed.
- Next: the owner reads the revision of the plan, native GPU and load points; this branch is
  pushed on his word.

## 2026-12-31 — TG-013 · The other engines in the bench, and one pull request for the branch

- The owner asked for a pull request once the tests and the workflow were up to date.
  `feature/tg-013-competitor-baseline` is advanced to `feature/tg-013-model-values`, which
  holds the bench, the bound read in the file and the tree of conjectures, and is pushed
  for one pull request to `main`.
- The bench had no record here. [Scope](icm/runs/s7-competitor-baseline/01-scope.md),
  [implementation](icm/runs/s7-competitor-baseline/02-implementation.md) and
  [validation](icm/runs/s7-competitor-baseline/03-validation.md) are written from the evidence
  of its 25 commits: modules for llama.cpp, LiteRT-LM, MNN, ExecuTorch and MLX, our engine
  as it is today, the laboratory witness, a record of provenance, a backend proved by the
  output. 35 short trials on the desk computer and on a OnePlus 15, each on the backend asked.
- **Nothing is measured.** The campaign started on 2026-12-31 and the owner stopped it
  before its end: the context of our engine was written in its code, and he wants the GPU
  engines measured under a larger load. No record of it is in the repository. The
  validation gate of the bench is failed for that reason.
- L19 is `@planned` again and its test is removed: the owner does not want a context past
  2,048 tokens computed on a processor alone. Its prompt and the record of llama.cpp are in
  [`fixtures/bonsai-1.7b`](fixtures/bonsai-1.7b/README.md), for a GPU path.
- The workflow of the real model, started by hand, runs N05 and L18. The guide of the bench
  no longer announces what is done.
- Checked on the desk computer: every `run` step of `ci.yml` replayed job by job, with
  Rust 1.100.1 and with cargo 1.81.0 for the minimum: 90 steps pass, the 4 that install a
  tool skipped. Not run before the pull request: the hosted runners, an ARM64 build.
- Next action: read the hosted checks of the pull request; then set the points of the
  campaign again, and take the context of the web module at its creation.

## 2026-12-31 — TG-013 · The command line reads the context bound of the 1.7B in its file

- The owner decided that the engine writes no value of a model: a context is chosen up to the
  length that the file declares, and `--set NAME=VALUE` gives any setting. [Scope](icm/runs/s7-model-values/01-scope.md).
  Branch `feature/tg-013-model-values` from `eee60f7`, in a checkout of its own, local only.
- The command of the 1.7B read 2,048 in its code. It now reads 32,768 in the directory of its
  file, before any weight. One more is refused by the name of the setting; whether the machine
  holds a context is the answer of the memory plan, before any allocation.
- Every other command of the 1.7B gives the same bytes and the same code as before, replayed
  on the pinned file.
- `--set` has the effect and the trace of the option it stands for. No option is removed or
  renamed. The literals check watches the files of the command of the 1.7B.
- Six scenarios, [N05 to N08](features/settings.feature) and [L18, L19](features/cli.feature),
  the first five each with a test seen failing on the baseline first. L19, a prompt of 2,593
  tokens against llama.cpp, stays `@planned`: by the owner's word a context that long is not
  computed on a processor alone. Its reference is recorded for a GPU path. [Deviations](icm/runs/s7-model-values/02-implementation.md#deviations):
  L09 reworded, two sentences of the README corrected, the bound and `--set` in one commit.
- `feature/tg-017-conjecture-tree` is merged into the branch at `0b1c788`, without conflict; its
  check passes here.
- Checked on the desk computer, Linux x86-64: the Rust tests, the linter, the 49 Python checks
  of the hosted workflow, the web modules, and the tests on the real files.
  [Not run](icm/runs/s7-model-values/03-validation.md#not-run): the hosted runners, ARM64, a phone. The validation gate is
  failed for that reason.
- Next action: the web module takes its context when it is created, 512 by default, up to the
  length of the file; then a revision of the plan for the GPU paths.

## 2026-12-31 — TG-017 · The tree of conjectures as a check of the repository

- The owner asked how to bring the tree into development, and approved the [scope](icm/runs/s7-conjecture-tree/01-scope.md)
  and its five decisions. Branch `feature/tg-017-conjecture-tree` from `2397380`, in a checkout
  of its own; local commits only, to rebase before the pull request.
- The Magnitude and HorizonKV studies and the tree entered Git, one commit each.
- `python3 scripts/check_conjectures.py` fails on a stale tree, a refuted root, a leaf that
  names a missing scenario, a measured scenario given as passed too early, or a trial rule
  changed after its measure. A contested or untested claim fails nothing. Six scenarios,
  [CJ01 to CJ06](features/conjectures.feature), state it; 18 tests hold them.
- Scenarios W03, A02, T01 and K01 name the leaves that decide them. W03 and NFR-06 now judge
  the 20 % GPU by GPU, on the median of the paired sessions of a campaign: the record
  refutes "in every session". T01 counts only a device of 4 to 6 GB.
- The hosted checks, the scope and validation contracts, the template and the development
  page use the check.
- Checked on the desk computer under Python 3.10, 3.11 and 3.14; 19 planted faults caught;
  the 199 Rust tests and the release build pass.
  [Not run](icm/runs/s7-conjecture-tree/03-validation.md#not-run): both hosted runners, Python 3.12, the WASM32 check and the WASI tests.
  The validation gate is failed for that reason.
- The lint fails on the desk computer under clippy 0.1.93, on a line of `main` that the branch
  does not touch; the hosted lint passes on `main` under clippy 0.1.100.
- `feature/tg-013-model-values` merged the branch locally at `b77c1b3`: do not rebase it alone.
- Next action: push the branch with that one, and read its workflow. Then remove the untracked
  copies of the three study folders from the other checkouts before they take `main`.

## 2026-12-31 — R&D · A tree of conjectures, refuted on the record, then tested

- The owner asked for a deterministic tree of conjectures over all the R&D data: first
  try to refute each one on what is recorded, then test the ones that remain.
  [Findings](research/conjectures/RESULTS.fr.md), [computed tree](research/conjectures/ARBRE.fr.md),
  [how to run it](research/conjectures/README.md). A side study like Magnitude and
  HorizonKV: new files only, no change to the engine, no Pulse run. It entered Git with TG-017.
- 65 conjectures in seven branches (exactness, browser, native, memory, hybrid models,
  endurance, method). `falsify.py` reads only recorded files and writes the same bytes at
  each run: 20 refuted, 5 contested, 27 standing, 13 untested; the root is contested.
  A refuted conjecture is set aside with its lesson and the conjecture that replaces it.
- Second pass, two trials on the desk computer, [rules](research/conjectures/trials/criteria.md)
  written before any run. `crossover` refutes its prediction: the 8-bit block table
  overtakes the 4-bit one near 130 rows, not within a factor of two of the 450 rows of
  the addition count. `floors` leaves standing "the table reads twice the weights of
  `panel4`" (3.35 to 5.84 times) and the exact equality of `panel4` with the scalar path.
  A first session of `floors` was discarded by its rule; its file is kept.
- A passage search (Voyage contextual embeddings, 3,580 passages, vectors outside Git)
  links each conjecture to the pages that speak of it. It decides nothing. It found
  measurements the tree lacked: the panel kernel and the kept helper threads on the
  OnePlus, now four conjectures more.
- Checks: `for test in research/conjectures/tests/test_*.py; do python3 "$test"; done`
  (six files, all pass), `python3 research/conjectures/falsify.py --check`. Ten faults
  planted one at a time in the code each made a test fail.
- Limits: thresholds marked "posé ici, après les données" were set after seeing the
  data; the trials ran on one desk computer; nothing was measured on the phone, on ARM
  or in a browser for this study. Drafts of the tree, of the passage search and of the
  pages were written by DeepSeek and checked line by line against the data.
- Next action: the owner ranks the open tests of the
  [programme](research/conjectures/RESULTS.fr.md#programme-de-tests); the cheapest is the
  revised crossover (conjecture N4c), a new trial under a new name on the desk computer.

## 2026-12-31 — R&D · What to take from HorizonKV for the KV cache

- The owner asked for the same study on HorizonKV. Read: [ashhart/HKV](https://github.com/ashhart/HKV)
  at commit `9e08461`; nothing of it was built or run. Other repositories bear the
  name; the owner has not confirmed this one.
  [Findings](research/horizonkv/RESULTS.fr.md), [their lines](research/horizonkv/SOURCES.md).
- It keeps 516 positions on the GPU and pages the rest from disk: at our 512 positions
  its paging does nothing. Taken: pages of 16 positions, a prompt prefilled on exact
  values, a kernel that reads the bytes, an atomic session. Left: disk in the decode
  loop, dropped positions, its 4-bit codes.
- Calculated on synthetic values ([rows](research/horizonkv/rounding.csv)): no 4-bit
  code loses less than 6.25%, ours on 8 bits loses 0.47%, their 8-bit record 0.65%.
  One scale per channel and per page holds 0.47% where channels are unequal.
  [Bytes](research/horizonkv/budget.csv): from 32 bits to Q8 a decode step reads up
  to 31% less at 512 positions; 4 bits beyond add 5%.
- Written, checked without a model (20 tests), **not run**: a [probe](research/horizonkv/tiers.py)
  of fourteen caches on the real weights, with its [rule and predictions](research/horizonkv/criteria.md)
  recorded first. The comparative bench held the computer; the owner then attached
  the run to the work on long contexts and compaction, model by model.
- Limits: reading only, part of it delegated to agents and marked so; their figures
  rest on 32 tokens and one machine. No engine code changed. A side study: no ICM
  run records, files left uncommitted on the branch of the bench.
- Filed at the owner's request, as raw material for the conjecture tree another agent
  builds: the three delegated readings, as written and marked as reported
  ([code](research/horizonkv/readings/mechanisms.md), [receipts](research/horizonkv/readings/evidence.md),
  [third parties](research/horizonkv/readings/replications.md)). One of their counts was
  redone from their receipts ([rows](research/horizonkv/digit_recall.csv)): of 36
  seven-digit numbers, the full cache misses 1, their 8-bit cold tier 5, their 4-bit one 9,
  on one model; no gap on a second. A far tier needs a recall test on long numbers.
- Next, when long contexts are pushed: run the probe at 512 positions to find its two
  controls again, then extend it to 2,048 positions and to the other models.

## 2026-12-31 — R&D · What to take from Magnitude

- The owner asked for an empirical study of [Magnitude](https://github.com/magnitudedev/magnitude)
  and of how to do better. Read at commit `1691bf5`; nothing of it was built or run.
  [Findings](research/magnitude/RESULTS.fr.md), [their lines](research/magnitude/SOURCES.md).
- By their own table, one-bit weights run at 15 to 42% of what their machines allow:
  each bit becomes a byte, then a product. Their admission rule lets 19.6% of error
  pass on a one-bit projection ([arithmetic](research/magnitude/admission.py)).
- Measured with their method on the desk CPU ([rows](research/magnitude/floors.csv)):
  the four-row path reads weights at 4 to 7% of the memory line on one to four fast
  cores, the LUT8 table of the edge study at 17 to 26%, 3.6 to 5 times faster.
- Limits: one x86 computer, synthetic weights, thermal throttling, not repeated. The
  phone was held by the comparative bench. The WebGPU part is a calculation on
  recorded series. No engine code changed. A side study: no ICM run records, files
  left uncommitted on the branch of the bench until the owner says where they go.
- Next: build the [lab](research/magnitude/README.md) for the phone's ARM64 and
  measure its memory line on one, two, four and eight threads.

## 2026-12-30 — TG-010 · Sizes of the figures

- [#67](https://github.com/jeremienunez/tacosGPU/pull/67) is merged and the chat is
  online. The owner then asked for an effect on the size of the figures, in the manner
  of GSAP. [W43 and W44](features/site.feature), written first.
- Five figures grow with what they say: both speeds of the race, 344 MiB, 18 bytes, the
  MiB received and the speed of an answer. Native CSS: no library, no font size that moves.
- The budget under the plan touched the edge of a phone. It has its margin back.
- [Record](icm/runs/s4-home-page-sizes/02-implementation.md). Under Node only, local
  only. Next: the owner looks at it on his phone, then says whether it goes in.

## 2026-12-30 — TG-010 · A README that follows the repository

- The owner asked for a README that updates itself as the project moves. Its figures,
  minimum Rust and models now come from [57 facts](docs/README_FACTS.md) read in the
  repository. One command writes them, and CI refuses a README that disagrees.
- [RD01 to RD07](features/readme.feature) were written first. Images are not reworded:
  the check asks for a new drawing. The progress bar and its weights did not change.
- Limits: sentences, the stage table and linked CI runs stay by hand. The
  [checks](icm/runs/s4-living-readme/03-validation.md) passed on GitHub before the
  merge of #68, and locally with it.
- Next: the owner reviews [#70](https://github.com/jeremienunez/tacosGPU/pull/70). Quick start,
  Roadmap, Contributing and License are being rewritten elsewhere, and their new
  headings must keep the links.

## 2026-12-30 — TG-013 · Correction of the review of #68

- The review of [#68](https://github.com/jeremienunez/tacosGPU/pull/68) at `1fd8c36` asked for nine corrections before the merge.
  They are on `correction/tg-013-hybrid-engine/pr-68`: the failing tests first, then
  one commit for each correction.
- **Command.** A plan of a hybrid file reads its
  [directory alone](docs/CLI.md#hybrid-files), of the length that the list of the
  admitted files gives, and a budget under the file is refused before the file is
  opened (l16). An `int8` group that the model does not take is refused when the
  settings are settled, for a plan as for a generation (l17). Helpers that do not all
  start leave their rows to the caller: same tokens, and the trace says
  `setting threads started <n>`.
- **Bench.** The [bench](research/hybrid/bench/README.md) makes a series another one
  when its prompt changes, asks one token time for each token, gives no rate for one
  token, holds a device by one lock, asks the browser in front only of a browser
  engine, and spends the time of a series pass by pass. A session recorded before is
  measured again.
- [Checks and limits](icm/runs/s7-hybrid-core/03-validation.md#review-of-pull-request-68):
  the laptop only; the phone did not run the correction, and the hosted checks are on
  its pull request. The front page is not changed: its list of files waits for the
  owner.
- Next: the owner asked for its pull request against `feature/tg-013-hybrid-engine`
  and for its merge there. Then run the validations of #68 again; the owner merges #68
  into `main`. `feature/tg-013-competitor-baseline` is to rebase after that.

## 2026-12-30 — TG-013 · The engine computes the hybrid files on the processor

- `tacosgpu-core` reads PTQ1_0 tables and the rotated basis and computes the hybrid
  Qwen3.5 graph, recurrent and attention blocks, with no dependency. `tacosgpu --model`
  [generates](docs/CLI.md#hybrid-files) with the 2B, 4B, 9B and 27B files: the tokens
  of the reference runtime, its text and its reason to stop. The 27B file parts from it
  at step 24 on a near tie.
- Every option is read through one [table of settings](docs/CLI.md#settings); a
  [ledger](docs/MEMORY.md#a-hybrid-file) counts the memory of a hybrid file before
  anything is allocated. The 1.7B path gives the bytes of before, on x86-64 and on a
  phone: 39 recorded commands.
- Each block of the real 2B file, attention included, meets
  [recorded values](docs/HYBRID.md#what-was-measured) alone: 8.3e-6 at most for a
  bound of 1e-4.
- Rebased on `main` at `bc3056c`. Nothing is pushed. H01 stays planned: the owner
  decides. No GPU path computes this graph and nothing here is a speed.
  [Checks and limits](icm/runs/s7-hybrid-core/03-validation.md).
  [Next](icm/runs/s7-hybrid-core/04-delivery.md), the witness of the WebGPU prototype,
  then the other engines on the phone.

## 2026-12-30 — TG-013 · Hybrid lab measured on the OnePlus

- The [phone record](research/hybrid/ONEPLUS.md) has one complete session
  per model in Chrome/WebGPU: 39.10 tok/s for 4B and 17.66 tok/s for 9B,
  desktop IDs on every call. BitGPU computes the tokens; the TacosGPU
  importer loads the file. [Replay](research/hybrid/replay.py) recomputes
  the medians from [prompt-free rows](research/hybrid/oneplus.csv).
- A session at 4% battery the day before decoded about 20% slower. Do not
  quote it as the phone's rate. From 30 December the harness closes
  background apps, waits for the phone to cool and no longer stops on a
  temperature. [Checks and limits](icm/runs/s7-hybrid-mobile/03-validation.md).
- Nothing is pushed and H01 stays open.
  [Next](icm/runs/s7-hybrid-mobile/04-delivery.md), compute the hybrid
  models in the Rust engine, CPU reference first.

## 2026-12-30 — TG-010 · Chat in Chrome, banners on GitHub

- The owner asked for the page and the README to be pushed together, in
  [#67](https://github.com/jeremienunez/tacosGPU/pull/67). His engine comes later
  and he rebases it.
- The first run in Chrome failed in the check: the made-up conversation of the
  layout step stayed on the page. The visit now starts from a page loaded again.
- [Chat](icm/runs/s4-home-page-chat/03-validation.md) passed in Chrome with the
  real model. [Banners](icm/runs/s4-readme-banners/03-validation.md) seen on GitHub
  in the light theme. Next: the owner merges, which puts the chat online, then
  opens it on his Android phone.

## 2026-12-30 — TG-010 · Banners of the README

- The owner asked for banners, interactive or not, then for a new table of
  measurements. [Seven drawings](docs/assets/readme/ASSETS.md#banners) in signs replace
  the first panel, four links and the table. The figures stay as text under it.
- [W39 to W42](features/site.feature), written first, read the signs, the instants
  and the figures again from [q1.rs](crates/tacosgpu-core/src/q1.rs) and the
  [baseline](research/baseline/README.md).
- [Record](icm/runs/s4-readme-banners/02-implementation.check.md). Under Node only,
  nothing is pushed. Next: open the README on GitHub in both themes and on a phone,
  then decide whether the three PNG panels follow.

## 2026-12-30 — TG-010 · Clear chat and its full screen

- The owner asked for a chat that is understood at once, with round tops and the
  whole screen while writing, then accepted the drawing. One
  [box](web/site/chat/box.css) holds the message, the model, the reasoning and
  Ask. [W35 to W38](features/site.feature) are new. W13, W21, W25 to W28 and W31
  are rewritten. All came first.
- Gone with the old box: signs over the field, folded questions, the four nested
  arches, figures in the margin, and the page that followed the last line.
- The owner does the engine himself. The page reads what it
  [announces](docs/WEB.md#what-an-engine-can-announce) and changes nothing in it.
- [Record](icm/runs/s4-home-page-chat/02-implementation.md). Under Node only:
  the Chrome checks are written and have not run, because nothing is pushed
  until the owner says so. Next: run them in the Home page workflow.

## 2026-12-30 — TG-010 · Three defects of the page online

- The page is online since 2026-12-30, at `3cd56b0`. Seen there: Copy half
  hidden after a long answer, bare ground under the wall, and licences saved
  instead of shown. [W31 to W33](features/site.feature), written first.
- The owner asked for the page in the README. It comes before the first command,
  with the weight of the download. [W34](features/site.feature), written first.
- [Record](icm/runs/s4-home-page-finish/02-implementation.md). W31 and W32 passed
  in Chrome. Nothing more is pushed until the owner says so.

## 2026-12-30 — TG-010 · Page online

- The owner asked for the workflow of GitHub Pages, and that we host nothing.
  [It](.github/workflows/pages.yml) sends the page alone, from `main` alone. The
  device downloads the model from Hugging Face. [W30](features/site.feature),
  written first.
- [Checks](icm/runs/s4-home-page-online/03-validation.md), all but the deployment
  itself, which needs `main`. Next, the owner
  turns Pages on in the settings. Until then nothing is online.

## 2026-12-29 — TG-010 · Try again after a stop

- The owner chose to offer Try again after a stop only, since a finished answer
  came back word for word. Copy stays under every last answer.
  [W29](features/site.feature) was rewritten first.
- [Checks](icm/runs/s4-home-page-again/03-validation.md) in Chrome with the real
  model: stopped at its first word, a question got its whole answer when asked
  again. Nothing is deployed.

## 2026-12-29 — TG-010 · Copy and Try again

- The owner asked for the two buttons under the last answer.
  [Copy](web/site/copy.mjs) is shared with the commands of the page. Try again
  sends the question in a new exchange, because the greedy sampler would repeat
  the same answer from the same context. [W29](features/site.feature), written first.
- [Checks](icm/runs/s4-home-page-acts/03-validation.md) in Chrome with the real
  model: asked twice, one question got the same answer, word for word. Another
  one needs a temperature in the engine, not asked for.
  Nothing is deployed.

## 2026-12-29 — TG-010 · Chat box of the home page

- The owner found the chat box foreign to the art direction and accepted a new
  drawing. The [box](web/site/chat/box.css) now uses folds, arches and signs:
  tabs for questions, [woven bytes](web/site/chat/weaves.mjs) under answers, a
  copper band for the field, one arch to ask and to stop, four to weigh the models.
- [W25 to W28](features/site.feature) and their tests were written first. W28
  checks positions with motion on. [Checks](icm/runs/s4-home-page-box/03-validation.md) in
  Chrome with the real model, on CPU.
- Copy, Try again and the weight before the first click wait for the owner.
  The engine and its API are unchanged and nothing is deployed.

## 2026-12-29 — TG-010 · Wall, loader and typefaces of the home page

- The owner chose three additions. The console now stands in front of
  [the README in signs](web/site/pictures/wall.mjs), with the mark around it.
  [128 signs](web/site/chat/loader.mjs) follow the bytes of the download.
  Gabarito and Figtree replace Jost and DM Sans on the page, not in the
  images of the README.
- [W22 to W24](features/site.feature) and their tests were written first.
  [Checks](icm/runs/s4-home-page-wall/03-validation.md) in Chrome with the
  real model, on CPU. The engine and
  its API are unchanged and nothing is deployed.
- The chat box inside the arch is being redrawn apart. Next, the owner decides
  whether it enters the page.

## 2026-12-29 — TG-010 · Home page composition and model menu

- The owner refused the first composition and chose another. The
  [page](web/site/page.mjs) now stands around the console, an arch whose rings
  are live gauges, and shows [four claims](web/site/pictures/claims.mjs) by one
  movement each. Every value comes from [design tokens](web/site/tokens/theme.css),
  held by a test.
- A [menu](web/site/models.mjs) offers Auto, 1.7B, 4B, 9B and 27B. Only the
  1.7B runs. The others stay closed with their reason. Scenarios
  [W18 to W21](features/site.feature).
- [Checks](icm/runs/s4-home-page-composition/03-validation.md) with the real
  model in Chrome on CPU. The owner refused BitGPU as an engine of the page:
  the larger models wait for our own hybrid graph, with no external
  dependency (TG-013). Nothing is deployed. [Next](icm/runs/s4-home-page-composition/04-delivery.md), try the
  page on a graphics card.

## 2026-12-29 — TG-010 · Home page correction for PR #63

- Owner request on [#63](https://github.com/jeremienunez/tacosGPU/pull/63) at
  `7d03fe1`: follow the project's structure, scenarios and records closely.
- The page has [scenarios W10 to W17](features/site.feature) and its web tests
  use their identifiers. They stay planned in the registry, which maps Rust
  tests. The message records moved from W07, already taken, to W09.
- The [page](web/site/page.mjs) is grouped by subject and calls only the public
  API. The [first run](icm/runs/s4-home-page/03-validation.md#earlier-runs)
  links each failed workflow. [Checks](icm/runs/s4-home-page-review/03-validation.md)
  and [next step](icm/runs/s4-home-page-review/04-delivery.md).

## 2026-12-29 — TG-010 · Home page with the engine in it

- The [browser API](docs/WEB.md#build-and-use) answers a conversation through
  the chat template, on CPU and WebGPU. [W09](features/worker.feature) covers
  the message records.
- The [home page](docs/WEB.md#home-page) runs the engine: a chat, its live
  figures and the path picked for the device. The
  [checks](icm/runs/s4-home-page/03-validation.md) use the real model in
  Chrome on CPU. The chat on a physical graphics card is unchecked.
- Nothing is deployed. [Next](icm/runs/s4-home-page/04-delivery.md), try the
  page on a graphics card, then let the owner decide where to host it.

## 2026-12-29 — TG-006 · First Rust integration

- [#61](https://github.com/jeremienunez/tacosGPU/pull/61) merged at
  `b409348`. [Core](https://github.com/jeremienunez/tacosGPU/actions/runs/52545667830),
  [roadmap](https://github.com/jeremienunez/tacosGPU/actions/runs/52545667800)
  and [paper](https://github.com/jeremienunez/tacosGPU/actions/runs/52545667714)
  passed on main.
- The [README](README.md) now leads with measured results and includes
  a [Rust caller](README.md#generate-from-rust), six badges and an FAQ.
  [Checks](icm/runs/s2-readme-rust/03-validation.md) cover the Cargo
  workspace pitfall, L03 outputs and the existing progress assets.
  [Next](icm/runs/s2-readme-rust/04-delivery.md), repeat the example
  when the native API changes.

## 2026-12-29 — TG-002 · Shared OnePlus control and KV decision

- [#60](https://github.com/jeremienunez/tacosGPU/pull/60) merged at
  `7137e70`. [Core](https://github.com/jeremienunez/tacosGPU/actions/runs/52541966674)
  and [roadmap](https://github.com/jeremienunez/tacosGPU/actions/runs/52541966522)
  passed. Its comparison missed the earlier [15-ID Adreno campaigns](research/baseline/README.md).
  All 54 observations across the four paths matched the same output digest.
- The owner chose [separate KV accounting](docs/MEMORY.md#nfr-03-and-the-kv-cache)
  for NFR-03. Admission still counts KV. [Checks](icm/runs/s0-device-baseline/03-validation.md)
  support both S0 items. [Next](icm/runs/s0-device-baseline/04-delivery.md),
  complete the target inventory as devices become available.

## 2026-12-29 — TG-012 · Devices and larger models

- [#59](https://github.com/jeremienunez/tacosGPU/pull/59) merged at
  `423f39e`. [Core](https://github.com/jeremienunez/tacosGPU/actions/runs/52538786723)
  and [roadmap](https://github.com/jeremienunez/tacosGPU/actions/runs/52538786660)
  passed. The public issue form preview showed all four categories.
- The [device matrix](docs/DEVICES.md) records the current 1.7B paths.
  [Desktop results](research/scaling/README.md) distinguish the PTQ1_0
  importer from BitGPU inference. The [five mobile tasks](TODO.md#mobile-scaling-experiments)
  are open and outside the weighted MVP.
- [Validation](icm/runs/s6-roadmap-update/03-validation.md) checked
  archived results, docs and both progress previews. [Next](icm/runs/s6-roadmap-update/04-delivery.md),
  verify 4B admission when OnePlus testing resumes.

## 2026-12-29 — TG-003 · Community guidelines

- [#58](https://github.com/jeremienunez/tacosGPU/pull/58) merged at
  `1886705`. The [contribution guide](CONTRIBUTING.md) now connects
  first-time contributors to local checks, the [conduct policy](CODE_OF_CONDUCT.md)
  and a single [issue form](.github/ISSUE_TEMPLATE/report.yml).
- [Local checks](icm/runs/s0-community/03-validation.md) covered the
  form schema, links, stage baseline and unchanged roadmap graphics.
  [Next](icm/runs/s0-community/04-delivery.md), preview the live form after merge.

## 2026-12-29 — TG-012 · RTX review base

- [#57](https://github.com/jeremienunez/tacosGPU/pull/57) merged into
  `main` at `38a857f`. The [ordered RTX projections](icm/runs/s6-rtx-projections/04-delivery.md)
  target this revision. The measured lab implementation is unchanged.
- Next, replay the close decisions on unseen prompts and another driver.

## 2026-12-29 — TG-013 · License notices for the experimental page

- Integrated the [MIT decision](icm/runs/s0-mit-license/04-delivery.md)
  from `c8afb7b`. The [lab credits](docs/LICENSING.md#optional-hybrid-lab)
  keep the adapted runtime and evaluation data under their upstream terms.
- [Desktop status](research/hybrid/README.md#validation-status) distinguishes
  the TacosGPU importer from the external compute backend. Both HTML pages
  displayed the full notices offline at 390 and 1280 pixels.
- The [mobile trial](icm/runs/s7-hybrid-mobile/01-scope.md) is still pending.
  Check device admission before loading the 4B build.

## 2026-12-29 — TG-002 · MIT licensing

- The owner selected the [MIT License](LICENSE) for TacosGPU.
  [The inventory](docs/LICENSING.md) separates external terms and
  [upstream notices](THIRD_PARTY_NOTICES) from the project license.
- [Checks](icm/runs/s0-mit-license/03-validation.md) cover the Cargo
  workspace, private npm package, browser artifacts and one-point
  roadmap update. Older entries reflect the decision at their date.
- [Handoff](icm/runs/s0-mit-license/04-delivery.md). KV accounting for
  NFR-03 remains open.

## 2026-12-28 — TG-012 / TG-013 · Mobile scaling backlog

- Added [five open tasks](TODO.md#mobile-scaling-experiments) for
  mobile 4B and 9B, a 27B stretch test, real dialogue, scored reasoning
  and post-V1 MoE expert offloading.
- [Checks](icm/runs/s6-scale-evaluation/03-validation.md) preserved
  the weighted roadmap and existing BDD status. No inference claim.
- [Next](icm/runs/s6-scale-evaluation/04-delivery.md), check 4B
  compatibility and the mobile memory budget.

## 2026-12-28 — TG-012 · Ordered RTX projections

- [#55](https://github.com/jeremienunez/tacosGPU/pull/55) merged at
  `fad0d63`, then [#56](https://github.com/jeremienunez/tacosGPU/pull/56)
  at `33eab0f`. The separate [RTX experiment](research/prefill/RTX.fr.md)
  at `311fefe` keeps 16 lanes and interleaves scales and dot values.
- [Validation](icm/runs/s6-rtx-projections/03-validation.md) recovered
  210/210 corrected sequences. Median decode changes against the prior
  path were +0.17% across workers and +0.20% in a single worker on the
  four matching traces. The median gain over BitGPU was 20.36% across five.
- [Next](icm/runs/s6-rtx-projections/04-delivery.md), test unseen traces
  on additional drivers. Keep the experimental build opt-in.

## 2026-12-28 — TG-012 · Review of the family policy

- [#55](https://github.com/jeremienunez/tacosGPU/pull/55) merged into
  `main` at `fad0d63`. The [family policy](icm/runs/s6-architecture-policy/04-delivery.md)
  targets that base. RTX projection experiments are separate.

## 2026-12-28 — TG-012 · Family-based attention on five prompts

- [#55](https://github.com/jeremienunez/tacosGPU/pull/55) is open
  with successful workflows. The [local architecture lab](research/prefill/ARCHITECTURE.fr.md)
  at `520bf50` has an optional demo at `17d4227`.
- [Validation](icm/runs/s6-architecture-policy/03-validation.md)
  found 350 native matches in 371 requests. All mismatches involved
  the same French prompt on RTX with either KV kernel. Four projection
  lanes recovered 159/159 matches in a separate RTX campaign at a cost.
- Intel consistently favored shared attention. Keep the experiment
  optional. [Next](icm/runs/s6-architecture-policy/04-delivery.md),
  measure the accuracy and cost of resolving close score decisions.

## 2026-12-28 — TG-012 · Review of the fixed sharing measurements

- [The review](icm/runs/s6-permanent-kv/04-delivery.md) targets
  `5a60b0e`. CI now checks the three-way reducer and replays its
  recorded data. New architecture experiments remain separate.

## 2026-12-28 — TG-012 · Permanent KV sharing on RTX and Adreno

- Opened [#54](https://github.com/jeremienunez/tacosGPU/pull/54)
  for the Intel study. All applicable checks passed on `e6af753`
  and on its merge at `5a60b0e`.
- [Separate evidence](icm/runs/s6-permanent-kv/03-validation.md)
  covers 216 verified generations. Sharing beat BitGPU for duration
  on every timed round. Against original attention, duration increased
  by 0.88–1.10% on RTX and decreased by 0.70–0.74% on Adreno.
- [Next](icm/runs/s6-permanent-kv/04-delivery.md), repeat on held-out
  workloads with one resident worker. No default changes.

## 2026-12-28 — TG-012 · Intel calibration review base

- [#53](https://github.com/jeremienunez/tacosGPU/pull/53) merged at
  `28586c9`. The [Intel measurements](icm/runs/s6-calibration-impact/04-delivery.md)
  target that base. New device comparisons stay separate from this review.

## 2026-12-28 — TG-012 · First response including model load

- [Startup measurements](icm/runs/s6-calibration-impact/03-validation.md#supplementary-startup-control-at-5ac04d5)
  cover 32 native digest matches in eight fresh Intel browser sessions.
  Calibration took 294.45 ms longer than the 481 rule in the median
  paired comparison. Keep the optional lab separate from the default.
- [Next](icm/runs/s6-calibration-impact/04-delivery.md), check earlier
  sharing on other lengths and prompt types.

## 2026-12-28 — TG-012 · Single-worker calibration check

- [Four policies](research/prefill/IMPACT.fr.md) share one loaded
  model and the same two pipelines. The driver at `ec95fb3` rotates
  their order. The reporter at `02e32c7` pairs observations by round.
- [Validation](icm/runs/s6-calibration-impact/03-validation.md) covers
  120 native digest matches across three Intel Xe-LPG launches with
  384 input tokens and 128 generated IDs. Keep calibration optional.
- [Next](icm/runs/s6-calibration-impact/04-delivery.md), measure
  startup directly and vary input lengths with earlier sharing.

## 2026-12-28 — TG-012 · Calibration review base

- [#51](https://github.com/jeremienunez/tacosGPU/pull/51) merged at
  `d27a32a`. [#52](https://github.com/jeremienunez/tacosGPU/pull/52)
  was retargeted to `main` and merged at `ba44bf5` with the same tested
  tree. [Calibration](icm/runs/s6-device-calibration/04-delivery.md)
  is ready for its own review. Follow-up timing stays separate.

## 2026-12-28 — TG-012 · Per-device attention calibration

- Opened [#51](https://github.com/jeremienunez/tacosGPU/pull/51)
  for profiling and [#52](https://github.com/jeremienunez/tacosGPU/pull/52)
  on top for adaptive dispatch. Both had successful workflows.
- The [local lab](research/prefill/CALIBRAGE.fr.md) at `1017d3f`
  adds a per-worker threshold from synthetic timing. The calibrated
  worker matched 24 desktop score rows in the test at `a05a5f8`.
- [Validation](icm/runs/s6-device-calibration/03-validation.md) covers
  252 pilot and 252 final outputs on Adreno, Intel and RTX. TacosGPU
  decoded faster than BitGPU on both traces. Long-input RTX TTFT
  favored BitGPU. Only two Intel sessions used shared reads.
- [Next](icm/runs/s6-device-calibration/04-delivery.md), compare
  the policies inside a single resident worker, including startup cost.
  The calibrated branch stays local and optional.

## 2026-12-28 — TG-012 · Adaptive attention on Intel Xe-LPG

- Local [opt-in lab](research/prefill/ADAPTIVE.fr.md) at `c2bb12b` adds
  a per-position choice for Intel Xe-LPG. The [demo](research/prefill/ADAPTIVE.fr.md#essayer-la-page-sans-serveur)
  at `f26a6d6` reports the number of paired predictions and setup time.
- [Validation](icm/runs/s6-adaptive-attention/03-validation.md) covers
  405 native replays and 20 full-logit boundary checks. With one Intel
  worker on the long input, the adaptive switch reduced median duration
  by 0.81% and fixed sharing by 4.23%. Both remain opt-in.
- [Next](icm/runs/s6-adaptive-attention/04-delivery.md), test other
  lengths and earlier switch points without changing worker placement.

## 2026-12-28 — TG-012 · Attention timing and prompt score replay

- [#50](https://github.com/jeremienunez/tacosGPU/pull/50) reached main
  at `4e6a6a6` with both switches off. The [profiling lab](research/prefill/profile/README.md)
  compares five attention kernels and checks all 151,669 first-choice
  logits on 13 plain fixtures against ordered CPU F32.
- [Hardware validation](icm/runs/s6-attention-profile/03-validation.md)
  at `a2a16f1` and `dc31166` reproduced 144 native output digests.
  Shared KV helped Intel decode by 2.10% at 384 input tokens but lost
  1.75% at 128. No automatic selection. [Next](icm/runs/s6-attention-profile/04-delivery.md),
  test a late switch against the fixed paths in repeated sessions.

## 2026-12-28 — TG-012 · Benchmark and device profiles merged

- [#47](https://github.com/jeremienunez/tacosGPU/pull/47),
  [#48](https://github.com/jeremienunez/tacosGPU/pull/48) and
  [#49](https://github.com/jeremienunez/tacosGPU/pull/49) reached `main`
  at `15267a7`, `2cafa68` and `3679648`. The [handoff](icm/runs/s6-gpu-variants/04-delivery.md)
  separates those merges from the opt-in decode experiments.

## 2026-12-28 — TG-012 · Independent decode experiments

- [Review stack and validation](icm/runs/s6-gpu-variants/03-validation.md)
  record #47, #48 and #49 in order. Separate local work at `c16bb15`
  adds [optional fused packing and shared KV](research/prefill/DECODE.fr.md).
- All 432 complete paired calls and 216 direct desktop calls matched
  the native output digests. The phone stopped at a 101.5 °C GPU sensor
  reading. The incomplete series was kept separate and rerun with
  cooling. The combined path did not consistently improve the control.
  [Next](icm/runs/s6-gpu-variants/04-delivery.md), isolate the costs on Intel.

## 2026-12-28 — TG-012 · Adreno 840 in Chrome Android

- The [optional four-lane build](research/prefill/ADRENO.fr.md)
  at `a261019` leaves the default lab and standard worker unchanged.
  [Device results](icm/runs/s6-adreno/03-validation.md) for 128 input and
  output IDs gave 120.16 tok/s versus 92.00 for the pinned BitGPU build.
  All 80 requests matched native output on two numeric fixtures.
- A GPU sensor peaked at 96.5 °C during alternating runs. No temperature
  attribution, endurance or release claim. [Next](icm/runs/s6-adreno/04-delivery.md),
  check score quality and test direct INT8 packing after attention.

## 2026-12-28 — TG-012 · INT8 prefill and attention lab

- Test `81b1c56` caught 8,192 fused gate/up pairs where Xe-LPG needs
  6,144. The [grid correction](web/gpu/graph.mjs) at `f4724f4` applies
  to both standard activation modes. No corruption was established.
- The [separate experiment](research/prefill/README.md) at `3886ac3`
  groups known prompt positions and splits attention into 32-key stripes.
  [Controlled trials and paired results](icm/runs/s6-prefill-lab/03-validation.md)
  isolate both effects. At 128 input and output tokens the INT8 candidate
  outpaced BitGPU on median decode by 23.36% on RTX and 44.03% on Intel.
  All 144 outputs matched the native fixtures. W03 remains planned.
- [Next](icm/runs/s6-prefill-lab/04-delivery.md), check logits and mixed
  prompts before sharing kernels with the default worker.

## 2026-12-28 — TG-012 · Longer desktop comparison

- [Core](https://github.com/jeremienunez/tacosGPU/actions/runs/52245421154),
  [real-model](https://github.com/jeremienunez/tacosGPU/actions/runs/52245421165)
  and [roadmap](https://github.com/jeremienunez/tacosGPU/actions/runs/52245421185)
  checks passed on the #46 merge `3a8ac98`.
- At `e269011` the [128-input comparison](icm/runs/s6-long-input/03-validation.md)
  matched native output on 72 requests. BitGPU led on first-token time
  and INT8 decode. TacosGPU led on F32 decode and total F32 latency.
  [Next](icm/runs/s6-long-input/04-delivery.md), test sharing projection
  work across prompt positions. W03 remains open.

## 2026-12-28 — TG-012 · Offline performance report

- [#45](https://github.com/jeremienunez/tacosGPU/pull/45) reached main at
  `2098043`, then [#46](https://github.com/jeremienunez/tacosGPU/pull/46)
  at `3a8ac98`. The [standalone report](docs/WEB.md#local-performance-report)
  adds observed prefill, a throughput chart and private local exports.
- [Desktop checks](icm/runs/s4-web-benchmark/03-validation.md) at `45ee0b1`
  covered both S4 measurement items on NVIDIA, Intel and WASM fallback.
  Next compare a longer matched input with BitGPU. Mobile and sustained
  checks remain open.

## 2026-12-28 — TG-011 · Standalone browser page

- The [offline package](docs/WEB.md#open-a-single-html-file) embeds the
  browser worker, three WASM variants and two shaders. The GGUF stays
  separate. The CI job checks the package and uploads only the HTML.
- [Desktop checks](icm/runs/s5-standalone-html/03-validation.md) on Chrome
  reproduced 128 native IDs on NVIDIA and Intel and restarted on CPU
  after abort. [Next](icm/runs/s5-standalone-html/04-delivery.md), check
  mobile compatibility and longer prompts. The release gate stays open.

## 2026-12-27 — TG-011 · Resident desktop decoder

- [GPU generation](docs/WEBGPU_GENERATION.md) keeps activations, the F32
  KV cache and greedy selection on the device. Readbacks fell from 28,156
  to 17 for the reference 15 + 128 case. GPU selection remains explicit.
- [Paired checks](icm/runs/s5-resident-decode/03-validation.md) reproduced
  128 IDs on both PC adapters. Intel time to first token still trails
  BitGPU. [Handoff](icm/runs/s5-resident-decode/04-delivery.md) leaves
  mobile validation open.

## 2026-12-27 — TG-011 · Bounded WebGPU projection

- [#42](https://github.com/jeremienunez/tacosGPU/pull/42) reached main at
  `6377911`. The [first GPU operation](docs/WEBGPU.md) runs one Q1_0
  projection from a verified tensor range. Rust plans the tiles and
  supplies scalar replay. WGSL uses only baseline features.
- [W07 and desktop browser tests](icm/runs/s5-webgpu-projection/03-validation.md)
  covered the full first attention query matrix on NVIDIA Blackwell
  and SwiftShader. Device loss induced between tiles restarted on WASM.
- [Handoff](icm/runs/s5-webgpu-projection/04-delivery.md). Next, check
  repeated projections inside an isolated worker and a resident GPU
  memory budget. Full generation, W02 and W05 remain open.

## 2026-12-27 — TG-010 · Explicit WASM imports

- Rust 1.100.1 failed to link the callbacks on [#43](https://github.com/jeremienunez/tacosGPU/pull/43)
  at `7b04139`. Test `56b3983` requires both env functions. Fix `938af0e`
  declares their module for the linker. [Local checks](icm/runs/s4-worker-imports/03-validation.md)
  passed on both tested toolchains. Rerun the feature CI after integration.

## 2026-12-27 — TG-010 · OnePlus Chrome generation

- [Chrome Android](icm/runs/s4-mobile-generation/03-validation.md) produced
  the same 128 IDs as the native replay on every request. Median decode
  was 1.317 tok/s in one SIMD worker versus 2.656 tok/s with four native
  threads. Throughput fell during the third measured response.
- [Handoff](icm/runs/s4-mobile-generation/04-delivery.md). Mobile offline
  operation, cancellation and restart remain to be tested. No engine change.

## 2026-12-27 — TG-010 · Local browser worker preparation

- [#41](https://github.com/jeremienunez/tacosGPU/pull/41) reached main
  at `54329cd`. The [worker](docs/WEB.md) on its own local branch uses
  SIMD128 or a separate scalar binary with one local Bonsai file.
- [Headless Chrome on Linux](icm/runs/s4-wasm-worker/03-validation.md)
  streamed eight expected IDs offline. Abort during prefill and decode,
  scalar reload and model integrity checks passed. W06 covers input bounds.
- [Handoff](icm/runs/s4-wasm-worker/04-delivery.md). Next, test the
  same worker in a mobile browser and reconcile TG-009 memory planning.
  W01, W04 and W05 remain open.

## 2026-12-27 — TG-009 · Session memory

- [#41](https://github.com/jeremienunez/tacosGPU/pull/41) merged into main
  at `54329cd`. The [CLI](docs/CLI.md#check-a-budget) now offers a JSON plan
  and an optional byte budget checked before reading tensor payloads.
- [M09–M12](icm/runs/s3-session-memory/03-validation.md) cover one checked
  F32 arena, cancellation and restart. Ten scalar sessions per context
  each allocated and released one arena on Linux and Android.
- [Handoff](icm/runs/s3-session-memory/04-delivery.md). Keep browser
  runtime memory separate when integrating the TG-010 worker.

## 2026-12-27 — TG-008 · Native ARM64 defaults

- [#40](https://github.com/jeremienunez/tacosGPU/pull/40) merged at
  `5fccffa`. The [native engine](docs/NATIVE.md) now uses four-row
  projections and up to four total threads on eligible ARM64 hosts.
  The text command and benchmark share automatic selection, a scalar
  override, startup fallback and per-response cleanup.
- [OnePlus verification](icm/runs/s3-arm-default/03-validation.md)
  measured 2.656 decode tok/s and 4.04 s TTFT without a thread option.
  All 128 choices agreed and the separate full score audit passed.
  The model still skipped 58. The lab baseline was 2.641 tok/s.
- [Handoff](icm/runs/s3-arm-default/04-delivery.md). Next check longer
  inputs and a matched llama.cpp baseline. A01 and A02 remain open.

## 2026-12-27 — TG-008 · Thread reuse submitted for review

- [#39](https://github.com/jeremienunez/tacosGPU/pull/39) reached main at
  `6da3194`. [#40](https://github.com/jeremienunez/tacosGPU/pull/40)
  targets main with the isolated thread experiment. The [handoff](icm/runs/s3-thread-reuse/04-delivery.md)
  separates local device and lab evidence from [CI](https://github.com/jeremienunez/tacosGPU/pull/40/checks).
  Default dispatch remains unchanged.

## 2026-12-27 — TG-008 · Thread reuse on the OnePlus

- The [four-row PR #39](https://github.com/jeremienunez/tacosGPU/pull/39)
  is open against main. The [thread experiment](research/oneplus/reuse/README.md)
  is on a separate local branch.
- [Five paired measurements](icm/runs/s3-thread-reuse/03-validation.md)
  gave 2.641 tok/s with three helpers for one response, versus 1.629
  with helpers recreated on every projection. Both used the same four
  threads and 4 GB ceiling. One pair was repeated after USB reconnection.
- [Handoff](icm/runs/s3-thread-reuse/04-delivery.md). Next, check longer
  inputs and cleanup. Default dispatch and A02 remain unchanged.

## 2026-12-27 — TG-008 · Five measured pairs complete

- After USB reconnection, the [completed comparison](icm/runs/s3-arm-generation/03-validation.md#completed-five-pairs-after-reconnect)
  replaces the interrupted pair in full. At four threads on the OnePlus,
  median decode improved from 0.702 to 1.627 tok/s and request time
  for 128 tokens fell from 200.91 to 86.15 s. Swap on the repeated pair
  is documented. Excluding that pair gives a 2.31 ratio instead of 2.32.
- [Local handoff](icm/runs/s3-arm-generation/04-delivery.md). Next compare
  a longer input at matched quality before any default change.

## 2026-12-27 — TG-008 · Full four-thread Android comparison

- [#38](https://github.com/jeremienunez/tacosGPU/pull/38) landed at
  `ebb137a`. The ten post-merge jobs passed.
- The [paired lab](research/oneplus/pairs/README.md) runs both kernels
  through every block and the full output head. Three measured pairs
  gave median decode 0.702 versus 1.627 tok/s on one OnePlus. All 128
  score fingerprints matched in the audit pair. This is a partial result.
- [Initial validation](icm/runs/s3-arm-generation/03-validation.md) records
  the ADB disconnect. Two pairs remain. Default dispatch is unchanged.

## 2026-12-27 — TG-007 merge and profiling base

- [#37](https://github.com/jeremienunez/tacosGPU/pull/37) reached main at
  `6150960`. All ten main checks passed. The roadmap now shows 86/138.
- [#38](https://github.com/jeremienunez/tacosGPU/pull/38) now targets main
  with the same 25-file diff. [Evidence](icm/runs/s3-arm-panels/04-delivery.md#parent-branches)
  distinguishes the PR checks from the post-merge runs. TG-008 is local.

## 2026-12-27 — TG-008 · Matched Q1_0 panels on ARM64

- [Four rows](docs/PANELS.md) share activation loads and retain ordered
  F64 reductions. The production generation path remains scalar.
- [Q15–16 and GB07](icm/runs/s3-arm-panels/03-validation.md) cover
  exact output and paired profile evidence. Across 32 and 512 visible IDs
  the median sum of seven first-block projection times on a OnePlus
  dropped from 80.418 to 20.355 ms and 80.393 to 20.398 ms, respectively.
- This completes the weighted S2 component profile. S3 ARM work remains
  open. [Next](icm/runs/s3-arm-panels/04-delivery.md), compare full
  generation at matched quality before any dispatch change.

## 2026-12-27 — TG-007 · Real first-block profiling

- [GB05–06](features/benchmark.feature) cover refusals and a checked real
  block replay. The [profile](docs/BENCHMARK.md#profile-block-zero-at-32-and-512-tokens)
  exports JSON samples and a paired CSV summary without adding clocks to core.
- [Linux x86-64 measurements](icm/runs/s2-profiling/03-validation.md) on
  32 and 512 visible IDs separate seven GEMVs from grouped attention.
  All 16 replays matched production state and new K/V words exactly.
- [Local handoff](icm/runs/s2-profiling/04-delivery.md). Next compare a
  candidate projection at both lengths on the same host and check equality.

## 2026-12-27 — TG-007 · OnePlus thread and cache trials

- The owner [stopped the 30-minute trial](icm/runs/s2-endurance/03-validation.md)
  at 391 s to prioritize a [short sweep](icm/runs/s2-ramp/03-validation.md).
  Six trials matched every ID under the 4 GB process limit. At 512 slots
  the laboratory worker gave 0.478, 0.575 and 1.319 decode tok/s for 1,
  2 and 4 threads. Single observations with eight output IDs each.
- [Reproduction](research/oneplus/README.md) uses a disposable copy.
  Production inference is unchanged. Parallel work on local
  `feature/tg-007-profiling` at `c14d22d` added the separate block profiler.
  [Device observations](icm/runs/s2-ramp/03-validation.md#independent-follow-up-on-the-same-phone)
  point to the Q1 projections. Compare a reusable pool at both lengths next.
  Endurance and physical 4 GB acceptance stay open.

## 2026-12-27 — TG-007 · Pinned generation and A01 rehearsal

- [#36](https://github.com/jeremienunez/tacosGPU/pull/36) merged at
  `5937a01`. [Publication passed](icm/runs/s2-roadmap-eta/03-validation.md#completion-checked-after-merge-2026-12-27).
  The 44 IDs, weights and automated README references are unchanged.
- The [generation worker and driver](docs/BENCHMARK.md) time real Bonsai
  requests and export JSON and CSV. [Validation](icm/runs/s2-generation/03-validation.md)
  covers GB01–04, the Linux series, verified cache states, both stop paths
  and five on-device logit tests. No 30-minute stability claim.
- The OnePlus ran with a verified 4,000,000,000-byte address limit.
  The [128 choices](icm/runs/s2-generation/03-validation.md#physical-oneplus-rehearsal)
  match the independent F32 oracle. The list omitted 58. Chat emitted
  `Blue` then EOS. These results do not close A01 on physical 4 GB hardware.
- [Local handoff](icm/runs/s2-generation/04-delivery.md) on
  `feature/tg-007-generation`. Next, repeat both cases on a 4 GB ARM64 board.

## 2026-12-27 — TG-006 weighted roadmap ETA

- [#36](https://github.com/jeremienunez/tacosGPU/pull/36) tracks
  [weighted progress toward S6](docs/ROADMAP_STATUS.md). The initial
  75/138 points became 83/138 after [#35](https://github.com/jeremienunez/tacosGPU/pull/35)
  completed the F32 oracle and llama.cpp comparison. A01 remains open.
- PRs verify the graphics. Only the workflow on `main` publishes them
  to `automation/roadmap-status`. The ETA awaits sufficient history.
- [Validation](icm/runs/s2-roadmap-eta/03-validation.md) covers the Python
  and Git tests. Next, check CI on the combined branch.

## 2026-12-27 — TG-006 full S12 scores on both Linux architectures

- [#35](https://github.com/jeremienunez/tacosGPU/pull/35) passed all 14 jobs
  at `83a947c`. Both [Bonsai runners](https://github.com/jeremienunez/tacosGPU/actions/runs/52122370247)
  agreed on all 57 first choices and the same maximum absolute error of
  5.722046e-6 against the F32 oracle. [S14](https://github.com/jeremienunez/tacosGPU/actions/runs/52122370248)
  passed on Linux x86-64, native ARM64 and WASI.
- The [validation record](icm/runs/s2-logits/03-validation.md#native-linux-checks)
  distinguishes the complete local llama.cpp comparison from the samples
  in CI. The [next task](icm/runs/s2-logits/04-delivery.md) is A01 on
  a physical 4 GB ARM64 device.

## 2026-12-27 — TG-006 full S12 scores on Linux x86-64

- After [#34](https://github.com/jeremienunez/tacosGPU/pull/34), [S13 and S14](features/generation.feature)
  check every S12 score against an independent scalar F32 calculation.
  The [measurements](docs/LOGITS.md) cover 8,645,133 scores, 57 matching
  winners and all ten decisions. The largest absolute engine error was
  5.722046e-6 against the oracle and 0.20603514 against llama.cpp.
- [Local validation](icm/runs/s2-logits/03-validation.md) includes the
  rebuilt llama.cpp records, WASI and ARM64 cross-builds. The next step
  is native ARM64 validation in model CI. A01 remains separate.

## 2026-12-27 — TG-006 project page and MVP roadmap

- The [README](README.md) shows how to reproduce L03 after [#33](https://github.com/jeremienunez/tacosGPU/pull/33).
  The FOLD / Dessau diagrams cover the CPU loop, sampled scores and cache costs.
- The [backlog](TODO.md#current-work) separates the remaining CPU checks,
  benchmarks, web MVP and mobile milestones. The [sprint bar](https://github.com/jeremienunez/tacosGPU/commit/d0fc60a64ca95dbed9d81570216db4f9254631ec)
  shows S2 and the S6 target. No release date or device speed is claimed.
- [Validation](icm/runs/s2-readme/03-validation.md) includes the
  [six core jobs](https://github.com/jeremienunez/tacosGPU/actions/runs/52116961705)
  and narrow, wide, light and dark previews. [Next](icm/runs/s2-readme/04-delivery.md)
  compare both S12 prompts to an independent scalar F32 implementation.

## 2026-12-27 — TG-006 CLI validation on both Linux architectures

- [#33](https://github.com/jeremienunez/tacosGPU/pull/33) at `4e85fa2` passed
  the [core checks](https://github.com/jeremienunez/tacosGPU/actions/runs/52111882723)
  and [Bonsai tests](https://github.com/jeremienunez/tacosGPU/actions/runs/52111882713).
  Both native runners reproduced the S12 outputs through the CLI.
- [Validation](icm/runs/s2-cli/03-validation.md#native-linux-checks) closes
  the ARM64 gap. The [handoff](icm/runs/s2-cli/04-delivery.md) leaves
  A01 open. Next, compare logits to an independent scalar F32 oracle.

## 2026-12-27 — TG-006 local CPU command

- [The CLI](docs/CLI.md) accepts plain input or one chat turn and streams
  complete UTF-8 fragments. Diagnostics, optional generated IDs and the
  stop reason go to stderr. [Implementation](icm/runs/s2-cli/02-implementation.md)
  covers the workspace, the cross-crate registry and the serial model tests.
- [Local validation](icm/runs/s2-cli/03-validation.md) on Linux x86-64
  passed L01–L05. Both S12 cases matched the recorded IDs, bytes and
  stops. WASI passed with both Unicode tables. ARM64 cross-builds passed.
- Next, verify the core and model workflows on both Linux runners for the
  CLI branch. [Stage 03](icm/runs/s2-cli/03-validation.check.md) still
  needs native ARM64 evidence. Logit thresholds and A01 remain open.

## 2026-12-27 — TG-005 merged and TG-006 CLI scoped

- [#32](https://github.com/jeremienunez/tacosGPU/pull/32) merged at `8443081`.
  [#31](https://github.com/jeremienunez/tacosGPU/pull/31) brought the same tree
  to `main` at [295fc9d](https://github.com/jeremienunez/tacosGPU/commit/295fc9d984672cc048d223a7177c5d311e874670).
  [Core](https://github.com/jeremienunez/tacosGPU/actions/runs/52108020709)
  and [Bonsai](https://github.com/jeremienunez/tacosGPU/actions/runs/52108020731)
  passed on that merge, including native ARM64.
- The [CLI scope](icm/runs/s2-cli/01-scope.md) starts from S12. The
  [scope check](icm/runs/s2-cli/01-scope.check.md) records the baseline.
  [L01–L05](features/cli.feature) are planned. Next, make the BDD registry
  check CLI tests alongside core tests and cover invalid input and streaming.
  Logit thresholds and the physical device trial remain open.

## 2026-12-27 — TG-005 seventh slice, native results and correction

- [#31](https://github.com/jeremienunez/tacosGPU/pull/31) at [2d11072](https://github.com/jeremienunez/tacosGPU/commit/2d1107251d50aa88bc25a63aed4c02c35ac6372b)
  passed native ARM64. [#32](https://github.com/jeremienunez/tacosGPU/pull/32) targets the sampler branch.
  [09e09d4](https://github.com/jeremienunez/tacosGPU/commit/09e09d4cc7d83e34e943ccd5962e46a270f457b6)
  runs X10 and S12 serially in the examples. [41fa9f3](https://github.com/jeremienunez/tacosGPU/commit/41fa9f314e47cd52645e53c1cf9e1de1efe61a1e)
  also rejects filtered or skipped joint runs.
- [Validation](icm/runs/s2-sampler/03-validation.md) records the original
  ARM64 gap, the passing workflows and the measured test-process memory.
  This covers two pinned outputs. A01 and long-context measurements remain open.
- [Handoff](icm/runs/s2-sampler/04-delivery.md) for review. Next, expose
  the bounded loop through the TG-006 CLI and replay both S12 prompts.

## 2026-12-27 — TG-005 seventh slice, local draft

- [#30](https://github.com/jeremienunez/tacosGPU/pull/30) landed in the text
  branch at `9f2b345` and [#29](https://github.com/jeremienunez/tacosGPU/pull/29)
  on main at `9feb411`. The three workflows passed on that baseline.
- [Greedy generation](docs/GENERATION.md) adds one decision per call, shared
  weights and separate caches. S01 and S09–S12 cover isolation, ordering,
  refusals, allocations and two pinned continuations.
- [Local evidence](icm/runs/s2-sampler/03-validation.md) covers x86-64 and
  WASI on synthetic inputs and x86-64 on Bonsai. No publication or merge.
  Next, run the candidate on native ARM64 and attach CI evidence before delivery.

## 2026-12-27 — TG-005 sixth slice: review of pull request 29

- **Where** — branch `correction/tg-005-text/pr-29`, cut from `feature/tg-005-text` at
  `463fa0f`, commits `8ac3211` to `dd79aba` and the records; [pull request 30](https://github.com/jeremienunez/tacosGPU/pull/30) (#30) into the
  feature branch. Not merged.
- **Review** — the owner reviewed [pull request 29](https://github.com/jeremienunez/tacosGPU/pull/29) (#29) at `6ab2487`: four remarks of the
  third priority, each reproduced first.
- **The markers of the template** — `write` checked its four markers alone, then cut them
  again with the text beside them. In a vocabulary that also holds `<|im_end|>` followed
  by a new line, the longer marker won and each turn lost its end token. The four tokens
  that the check finds are now written as they are, and the roles and the new lines are
  read with no marker. X02 and X04 hold it. llama.cpp takes the longer marker: this is a
  second difference on purpose, and the pinned vocabulary has no such marker. Fault of
  `82437e0`.
- **A working row that no row can be** — where a count is 32 bits, one piece of 76,695,845
  letters was refused with a length past `isize::MAX` bytes; it is now `SizeOverflow`.
  X06 holds both sides of the limit. Fault of `82437e0`.
- **The scripts** — `reference_chat.py` refuses the tokens of a prompt stated twice or
  cut; `reference_chat_answer.py` runs its program by its absolute path. Faults of
  `f6da839`.
- **Node.js 22** — the new step of X06 made the `wasm-test` job stop with SIGSEGV on
  `1503071` ([52089781382](https://github.com/jeremienunez/tacosGPU/actions/runs/52089781382), [52089928297](https://github.com/jeremienunez/tacosGPU/actions/runs/52089928297)). A WASM program of a few lines that holds a text of
  more than about 32 MB stops the same way, with nothing of the engine. The tests now run
  with `--no-incremental-marking`; no test was changed.
- **Checks** — tests first, failing locally before the corrections; then, once, what the
  changes touch. 15 deliberate faults on the new lines, each caught. Green on `dd79aba`:
  [52090988857](https://github.com/jeremienunez/tacosGPU/actions/runs/52090988857) and [52090990961](https://github.com/jeremienunez/tacosGPU/actions/runs/52090990961), six jobs each; both records found again by llama.cpp,
  [52090990972](https://github.com/jeremienunez/tacosGPU/actions/runs/52090990972); X10 on the real file with the same four scores, [52090991023](https://github.com/jeremienunez/tacosGPU/actions/runs/52090991023).
  [Validation record](icm/runs/s2-text/03-validation.md#review-of-pull-request-29).
- **Not done** — the 72 and 45 faults of the slice were not run again, nor the whole core
  locally as WASM32. The commit of the records carries `[skip ci]`.
- **Left to the owner** — `encode`, used alone, still names that working row; three
  scripts merged earlier run their program as it is named; what llama.cpp writes with
  the longer marker is in no record; Node.js 22 without the option may stop on a program
  that holds the pinned model, which may matter for TG-010.
- **Next** — on the owner's word, merge [pull request 30](https://github.com/jeremienunez/tacosGPU/pull/30) (#30) into `feature/tg-005-text`; its
  checks then run once on the feature branch, and the merge of #29 into `main` is his.

## 2026-12-27 — TG-005 sixth slice: a text through the model

- **Delivered** — on `feature/tg-005-text`, proposed as [pull request 29](https://github.com/jeremienunez/tacosGPU/pull/29) (#29). Not
  merged. Run [s2-text](icm/runs/s2-text/04-delivery.md), four records, each gate `pass`.
- **What it gives** — `ChatTemplate::read` and `write`: the messages of a conversation
  become the tokens of the pinned model, written as the chat template of its file
  writes them, then the opening of the answer. `JoinedText`: the parts of a text, put
  together before the cut. `TextOut`: the bytes of tokens in, whole characters out.
  `sha256`, by which a template is known. Two folders of the core, `conversation/` and
  `text/`: no dependency, no `unsafe`, no allocation.
- **No template is run** — the engine knows one template by the SHA-256 of its text and
  writes its layout. The text of the template is a file of the publisher: it is nowhere
  in the repository.
- **Where the expected tokens come from** — llama.cpp at the pinned revision, through a
  third short program, `reference_chat`, which has it run the template that a file
  stores: 31 conversations with a small vocabulary, read three ways, and 33 with the
  pinned file, read two ways. Both Linux runners write both records again.
- **The owner's study** — its four requests to the consumer of the tokenizer are held:
  a marker that a person typed is text (X03, X04, X10), the parts of a text are joined
  before the cut (X07), nothing is cut to fit a row and each row says what it needs
  (X06, X07, X08). One difference from llama.cpp, on purpose and shown case by case:
  the six user-defined markers typed by a person are text.
- **Evidence** — CI green on `6ab2487`. X01 to X09 on x86-64, native ARM64, WASM32 and
  Rust 1.81, with each table ([52083212208](https://github.com/jeremienunez/tacosGPU/actions/runs/52083212208), [52083339867](https://github.com/jeremienunez/tacosGPU/actions/runs/52083339867)). Both records of the
  conversations found again on both architectures, 374 and 356 lines ([52083339744](https://github.com/jeremienunez/tacosGPU/actions/runs/52083339744)).
  X10 on the real file on both ([52083339745](https://github.com/jeremienunez/tacosGPU/actions/runs/52083339745)): a conversation of two messages gives the
  33 tokens of the reference run; through the 28 blocks the highest score names token
  10331, `Blue`, then the end token, the whole answer of the reference run; the four
  scores printed are the same numbers on both runners and locally. 72 deliberate faults
  in the Rust code, 71 caught and one that changes nothing; 45 in the scripts, 44
  caught and one that changes nothing. [Validation record](icm/runs/s2-text/03-validation.md).
- **Found on the way** — four cases that the test of the script lacked, found by
  removing its controls one at a time; a branch for a system message in the first
  place that no record could tell, removed; for an answer in the last place, llama.cpp
  writes a think block of its own and opens another answer: the engine refuses the
  conversation.
- **Limits** — one template, for messages that are a role and a plain text; one
  conversation of 33 tokens through the real file; X10 holds which token is highest,
  not a score; the bound of a conversation is held as WASM32 alone; no token is chosen
  by the engine and nothing generates; no speed.
- **The owner's review** — received on 2026-12-27 for pull request 29, four remarks of
  the third priority, listed in the [delivery record](icm/runs/s2-text/04-delivery.md#open-items). None is corrected on the
  feature branch.
- **Still the owner's** — the decisions of the [delivery record](icm/runs/s2-text/04-delivery.md#open-items); from earlier
  slices, three lengths held against `usize` alone, the modules outside the lists of
  the workflow of the real model, the licence of this project.
- **Next** — correct the four remarks on `correction/tg-005-text/pr-29`, tests first,
  as a pull request into `feature/tg-005-text`.

## 2026-12-27 — TG-005 fifth slice merged

- **Merged** — [pull request 28](https://github.com/jeremienunez/tacosGPU/pull/28) (#28), the correction of the owner's review, into
  `feature/tg-005-session` as `c5b47c3`; then [pull request 27](https://github.com/jeremienunez/tacosGPU/pull/27) (#27) into `main` as
  `b84bf96`. Both on the owner's word, given for the two at once.
- **Between the two** — the checks of pull request 27 started by themselves on `c5b47c3`
  and passed: "Core correctness" [52068740912](https://github.com/jeremienunez/tacosGPU/actions/runs/52068740912) and [52068743700](https://github.com/jeremienunez/tacosGPU/actions/runs/52068743700), six jobs each, and "Real
  model import" [52068743722](https://github.com/jeremienunez/tacosGPU/actions/runs/52068743722). S02 to S07 pass on x86-64, on native ARM64, as WASM32 and
  with Rust 1.81, with each table of the classes; S08, D08, B07, V04, R05, M08 and G01
  on the real file on both architectures, S08 at the same largest distances. Nothing
  was replayed locally: the tree is the one that was checked before the merge.
- **On `main`** — "Core correctness" [52069339470](https://github.com/jeremienunez/tacosGPU/actions/runs/52069339470), six jobs passed, and "Real model import"
  [52069339456](https://github.com/jeremienunez/tacosGPU/actions/runs/52069339456). The tree is the tree that was validated.
- **Recorded here** — in the first commit of the next branch, as after each merge: no
  commit was made on the feature branch while it was under review.
- **TG-005** — its fifth slice is merged: numbers of tokens through every block, with
  their keys and their values in a cache that the caller lends. No text goes through
  the model yet, and nothing chooses a next token.
- **Still the owner's** — three other lengths, in slices that are merged, are held
  against `usize` alone, as `cache_len` was: `block_working_len`,
  `Tokenizer::working_len` and `Q1Matrix::byte_len`; 16 Python modules and two support
  files of the Rust tests are in neither list of the workflow of the real model; the
  step that fetches the files of BitGPU waits seven seconds in all before it gives up;
  the licence of this project is not chosen; the other decisions of the
  [delivery record](icm/runs/s2-session/04-delivery.md).
- **Next** — scope the sixth slice of TG-005 on `feature/tg-005-text`: a text through
  the model, with the three requests of the owner's study that need a text.

## 2026-12-26 — TG-005 fifth slice: review of pull request 27

- **Where** — branch `correction/tg-005-session/pr-27`, cut from
  `feature/tg-005-session` at `e0be4d8`, commits `447316b` to `ca2bf60` and the records;
  [pull request 28](https://github.com/jeremienunez/tacosGPU/pull/28) (#28) into the feature branch. Not merged.
- **Review** — the owner reviewed [pull request 27](https://github.com/jeremienunez/tacosGPU/pull/27) (#27) at `e0be4d8`: one fault of
  the second priority, and two optional remarks of the third.
- **The longest row** — `cache_len` gave a length for every count of bytes that a
  `usize` holds. A row of Rust is at most `isize::MAX` bytes long, half of that. Where
  a count is 32 bits, as in WASM32, the pinned model had a length up to a context of
  18,724 tokens, and a row exists up to 9,362: 2,147,418,112 bytes there, 2,147,647,488
  at 9,363. `cache_len` now refuses bytes past `isize::MAX` with `SizeOverflow`, as the
  review writes it. The memory plan still counts bytes up to what a count holds: its
  figure is for a budget. S03 holds the limit against exact arithmetic for each of the
  32,768 contexts of the pinned model. Fault of `23453a8`.
- **A cache against the weights** — `advance` refuses with `InvalidLength` a cache of a
  longer context than the weights were trained for, as the review writes it, before
  the full cache and before the token. S05 holds it. Gap of `23453a8`.
- **Paths** — `scripts/operator_float32.py` and `scripts/operator_oracle.py` join both
  lists of paths of the workflow of the real model, 39 each: the scripts of the two
  records of BitGPU import them themselves. Lists of `2c377ec`, kept by `1354880`.
- **Checks** — tests first, failing locally before the corrections: S03 as WASM32 at
  the context 9,363, S05 natively, 4 problems for the paths. After them, once, on two
  cores: formatting, Clippy 1.95.0 and 1.100.1, the tests of the workspace with Rust
  1.95.0 and 1.81.0, the core as WASM32 under Node.js, each with both tables of the
  classes. 14 deliberate faults on the new lines, each caught. Runs [52026948801](https://github.com/jeremienunez/tacosGPU/actions/runs/52026948801) and
  [52026973571](https://github.com/jeremienunez/tacosGPU/actions/runs/52026973571) on `ca2bf60`, six jobs each, and [52026973564](https://github.com/jeremienunez/tacosGPU/actions/runs/52026973564) on the real file, where
  S08 prints the same largest distances on both architectures.
  [Validation record](icm/runs/s2-session/03-validation.md#review-of-pull-request-27-447316b-to-ca2bf60).
- **One job run again** — in [52026973564](https://github.com/jeremienunez/tacosGPU/actions/runs/52026973564) the x86-64 job stopped at its first attempt
  on the step that fetches the files of BitGPU: the server that holds them answered
  503 four times in seven seconds, while the ARM64 job passed the same step. Run again
  once, it passed.
- **Not done** — the 35 local commands and the faults of the slice were not run again,
  S08 was not run locally, and the tests alone were not pushed apart. The commit of the
  records carries `[skip ci]`.
- **Limits** — the control of the row is held where a count is 32 bits, by the
  `wasm-test` job alone: no 64-bit machine reaches it with a model that exists, and a
  fault in it passes every native run. The cache against the trained context is held on
  the small model.
- **Left to the owner** — three other lengths, in slices that are merged, are held
  against `usize` alone, as `cache_len` was: `block_working_len`,
  `Tokenizer::working_len` and `Q1Matrix::byte_len`; B05 and D07 hold that limit as the
  largest length given. 16 Python modules and two support files of the Rust tests are
  still in neither list of the workflow of the real model. The step that fetches the
  files of BitGPU waits seven seconds in all before it gives up.
- **Next** — on the owner's word, merge [pull request 28](https://github.com/jeremienunez/tacosGPU/pull/28) (#28) into
  `feature/tg-005-session`; its checks then run once on the feature branch, and the
  merge of #27 into `main` is his.

## 2026-12-26 — TG-005 fifth slice: the tokens of a text through every block

- **Where** — branch `feature/tg-005-session`, commits `a2366c5` to `abd6c8a` and the
  records; [pull request 27](https://github.com/jeremienunez/tacosGPU/pull/27) (#27). Not merged.
- **What** — `ModelConfiguration::cache_len` gives the length of the row of a cache for
  a context; `KvCache::new` cuts an empty cache in a row of the caller, whose length
  states the context; `ModelWeights::advance` takes one token through every block and
  the cache holds one token more. A full cache refuses the next token with a new
  refusal, `ContextFull`: nothing slides and nothing is dropped. A refused token leaves
  the cache as it was. Nothing is allocated. For the pinned model at context 512, in
  bytes: 117,440,512 for the cache, 8,192 for the state, 93,184 for the working row,
  606,676 for the scores. [Page of the cache](docs/SESSION.md).
- **The owner's study** — of its four requests to the consumer of the tokenizer, this
  slice holds one: a limit of capacity is reported, never worked around. The three
  others need a text, and are requirements of the next slice in the [TODO](TODO.md).
- **Where the expected values come from** — none from the engine. For the small model,
  [model_session.py](scripts/model_session.py) chains the Python second writing of a block for two texts
  and writes a [record](fixtures/session/README.md) of 27 lines. For the real file, [session_reference.py](scripts/session_reference.py)
  reads the scores that BitGPU keeps after its last block, at a pinned revision, and
  writes a [record](fixtures/bonsai-1.7b/README.md) of 16 lines; the "Real model import" workflow fetches the
  files and wants the record found again.
- **Evidence** — S02 to S07 on x86-64, native ARM64, WASM32 and Rust 1.81, with each
  table of the classes of characters: "Core correctness" [52021468471](https://github.com/jeremienunez/tacosGPU/actions/runs/52021468471) and
  [52021588032](https://github.com/jeremienunez/tacosGPU/actions/runs/52021588032), six jobs each. S08 on the real file on both architectures: "Real model
  import" [52021588039](https://github.com/jeremienunez/tacosGPU/actions/runs/52021588039), 14.72 seconds on x86-64 and 23.20 on ARM64, with the same
  largest distances as the local run, 2.861023e-5 for a score and 4.8828125e-4 for a
  size, where the test requires less than 2.0e-4 and 2.0e-3. One local run of 35
  commands, the script ones under Python 3.9.25 and 3.12.16. 44 deliberate faults in
  the Rust code, each caught. [Validation record](icm/runs/s2-session/03-validation.md).
- **Found by the faults** — in the scripts, 32 faults, 31 caught. The one that passed
  made a `>=` a `>` on a gap of 0.001 between two 32-bit scores: no two such scores
  are exactly that far apart, so the control had no edge and the fault changed nothing.
  The gap is now 1/1024, and the test holds a pair exactly that far apart. In the Rust
  tests, three gaps were seen while the faults were listed, before any series: every
  test lent the working row of the context; no state of a wrong length met a full
  cache; one cache of another model stood for two different sizes. S02, S04 and S05
  hold them now.
- **The owner's** — three refusals are written and reached by no test: `SizeOverflow`
  from `KvCache::new`, `SizeOverflow` and `InvalidShape` from `advance`. A cache knows
  two sizes of its model, the number of blocks and the length of a key: a cache cut for
  another model with these two sizes is taken. The memory plan does not add the rows of
  a text by itself. The other decisions are in the [delivery record](icm/runs/s2-session/04-delivery.md).
- **Limits** — numbers of tokens, not a text; no token is chosen, and S01 stays
  planned. On the real file, one text of 12 tokens against one other engine, within a
  distance: nothing about llama.cpp, which is TG-006. A full cache is held on the small
  model alone. Keys and values are 32-bit floats. No device, no browser; between one
  and two seconds for a token on the runners of the CI, and no test holds a speed.
- **Next** — once pull request 27 is merged, cut `feature/tg-005-text` from `main` and
  scope the sixth slice of TG-005: a text through the model, with the template that
  alone writes the markers, the parts of a text joined before the cut, and a long piece
  never cut to fit a row.

## 2026-12-26 — TG-005 fourth slice merged

- **Merged** — [pull request 26](https://github.com/jeremienunez/tacosGPU/pull/26) (#26) into `main` as `fbc3634`, by the owner, at
  21:25 UTC, without a remark. The automatic review that the repository runs on a pull
  request ended on `d8bed8b` without a finding.
- **On `main`** — "Core correctness" [52010905648](https://github.com/jeremienunez/tacosGPU/actions/runs/52010905648), six jobs passed; "Real model import"
  [52010905753](https://github.com/jeremienunez/tacosGPU/actions/runs/52010905753), on x86-64 and on native ARM64; "Reference runtime" [52010905576](https://github.com/jeremienunez/tacosGPU/actions/runs/52010905576), on both.
  The tree is the tree of `d8bed8b`, the one that was validated: nothing was replayed
  locally.
- **Recorded here** — in the first commit of the next branch, as after each merge: no
  commit was made on the feature branch while it was under review.
- **TG-005** — its fourth slice is merged: the tokens of a text, and the bytes of a
  token. No token of a text goes through the 28 blocks yet, nothing keeps the keys and
  the values of a text, and nothing chooses a next token.
- **Still the owner's** — the licence of this project, with records that derive from
  llama.cpp, from Unicode data and from the owner's study; which table of the classes
  is the default once both are measured on a device; the other decisions of the
  [delivery record](icm/runs/s2-tokenizer/04-delivery.md).
- **Next** — scope the fifth slice of TG-005 on `feature/tg-005-session`: the bounded
  cache of the keys and the values, and the blocks chained for the tokens of a text.

## 2026-12-26 — TG-005 fourth slice: the tokenizer

- **Where** — branch `feature/tg-005-tokenizer`, commits `969eca5` to `8410d36` and the
  records; [pull request 26](https://github.com/jeremienunez/tacosGPU/pull/26) (#26). Not merged.
- **What** — `Tokenizer::read` gives the tokenizer that a model file stores, checked
  token by token and merge by merge; `Tokenizer::encode` the tokens of a text;
  `Tokenizer::token_bytes` the bytes of a token. The lists stay in the file: for the
  pinned model the caller lends one row of 4,520,472 bytes that is kept and one of
  2,097,152 bytes for the reading, and at work seven 32-bit numbers per byte of the
  longest piece of a text. Nothing is allocated. [Tokenizer page](docs/TOKENIZER.md).
- **The owner's study** — on 2026-12-26 the owner gave a study of the cut of Unicode
  text, with its sources. The slice takes it in: its two tables of the classes of
  characters, byte for byte (8,328 bytes, and 4,473 behind the feature
  `tiny-character-table`); the cut as borrowed slices, `text_pieces`; its 52 named
  texts and its campaign of 133,481 texts; a third way to read markers,
  `Markers::AsText`, for what a person typed. The table of the first writing, the 797
  runs of the record, is replaced.
- **Where the expected values come from** — none from the engine. The classes are read
  in the source of llama.cpp at the pinned revision; the tokens are those of its
  `llama-tokenize`, for a [small vocabulary](fixtures/tokenizer/README.md) that a person can read whole and
  for the pinned file; the ends of the pieces are those of its own cut, through
  `reference/reference_pieces.cpp`, a short program built with it. The "Reference
  runtime" workflow builds llama.cpp and wants the four records found again on both
  Linux runners.
- **Evidence** — D01 to D07, D09 and D10 on x86-64, native ARM64, WASM32 and Rust 1.81,
  with each table: "Core correctness" [52007046815](https://github.com/jeremienunez/tacosGPU/actions/runs/52007046815) and [52007053070](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053070), six jobs each. D08
  on the real file on both architectures, with each table: "Real model import"
  [52007053120](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053120). D11, the campaign, 3,583,260 ends without a difference, with each
  table on both architectures: "Reference runtime" [52007053013](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053013). One local run of 24
  Rust commands and one of 35 script commands, these under Python 3.9.25 and 3.12.16.
  136 deliberate faults in the Rust code with the standard table, 47 with the tiny one,
  115 in the scripts. [Validation record](icm/runs/s2-tokenizer/03-validation.md).
- **Found by the faults** — in the Rust code, four cases that no text held: a type of
  token that shares its low byte with a type that is read, a carriage return in white
  space, a letter that begins with the first byte of the long s, a form feed between
  two letters. In the scripts, 21 faults passed a first series, 14 of them in the
  script that writes the small vocabulary, which had no refusal test; it has 22, and a
  control that it lacked.
- **Found by the runners** — two things that the development machine could not show.
  The Clippy of the CI, 1.100, has a lint that the local 1.95 has not: one line of a
  test. And the benchmark as WebAssembly showed the standard table slower than the
  tiny one on texts of ASCII: with that table and that target the compiler did not
  put the read of a character in line. It is now always in line; the standard build
  cuts as WebAssembly up to twice as fast, and the three other builds are byte for
  byte the same files as before.
- **Measured once** — by throwaway programs, held by no test: the 1,110,404 tokens that
  the study computed for 131,236 texts of its campaign are those of the engine on the
  pinned file; the tokens of `Markers::AsText` on the pinned file are those of
  `llama-tokenize` on a copy of the file whose user-defined markers are typed as
  control markers.
- **The owner's** — the licence of what is derived: the classes from a table of
  llama.cpp (MIT), the tables from Unicode data, the texts and the campaign from the
  study; the licence of this project is not chosen. Two files of bytes are committed,
  with an exception in `.gitignore`. A merge that waited and whose pair has changed
  must be dropped: only D08, on the real file, sees that fault. The other decisions are
  in the [delivery record](icm/runs/s2-tokenizer/04-delivery.md).
- **Limits** — a text is given whole, with its markers. No template writes a
  conversation, nothing joins the parts of a text, no text is put back together from
  several tokens. No normalization: a text that is not composed gives other tokens
  than the tokenizer of the publisher, as in llama.cpp. No device, no browser; the
  figures of the benchmark are those of shared machines.
- **Next** — once pull request 26 is merged, cut `feature/tg-005-session` from `main`
  and scope the fifth slice of TG-005: the bounded cache of the keys and the values,
  and the 28 blocks chained for the tokens of a text.

## 2026-12-26 — TG-005 third slice merged

- **Merged** — [pull request 25](https://github.com/jeremienunez/tacosGPU/pull/25) (#25), the correction of the owner's review,
  into `feature/tg-005-block` as `a738cf8`, on the owner's word; then
  [pull request 24](https://github.com/jeremienunez/tacosGPU/pull/24) (#24) into `main` as `c08c1ad`, by the owner.
- **Between the two** — the checks of pull request 24 started by themselves on `a738cf8`
  and passed: "Core correctness" [51976394092](https://github.com/jeremienunez/tacosGPU/actions/runs/51976394092) and [51976401443](https://github.com/jeremienunez/tacosGPU/actions/runs/51976401443), six jobs each, and "Real model
  import" [51976401442](https://github.com/jeremienunez/tacosGPU/actions/runs/51976401442). B01 to B06 pass on x86-64, on native ARM64, as WASM32 and with Rust
  1.81; B07, V04, R05, M08 and G01 on the real file on both architectures; the record of
  the block is found again on both Linux runners, 38 lines. Nothing was replayed
  locally, on the owner's word: the tree is the one that was checked before the merge.
- **On `main`** — "Core correctness" [51976900479](https://github.com/jeremienunez/tacosGPU/actions/runs/51976900479), six jobs passed, and "Real model import"
  [51976900473](https://github.com/jeremienunez/tacosGPU/actions/runs/51976900473). The tree is the tree that was validated.
- **Recorded here** — in the first commit of the next branch, as after each merge: no
  commit was made on the feature branch while it was under review.
- **TG-005** — its third slice is merged: one token through one block, with the product
  of a table through its view, and the output scores. No text is cut into tokens yet,
  and no token goes through the 28 blocks in a test.
- **Still the owner's** — 18 modules that the scripts of the workflow of the real model
  import in chain are in neither of its lists; the record of B07 derives from a
  repository under the MIT licence, and that workflow fetches three of its files; the
  licence of this project is not chosen.
- **Next** — scope the fourth slice of TG-005 on `feature/tg-005-tokenizer`: the
  tokenizer of the pinned model, held against the token ids of the reference run.

## 2026-12-26 — TG-005 third slice: review of pull request 24

- **Where** — branch `correction/tg-005-block/pr-24`, cut from `feature/tg-005-block` at
  `5a82d14`, commits `ce4910c` to `5151e47` and the records; [pull request 25](https://github.com/jeremienunez/tacosGPU/pull/25) (#25)
  into the feature branch. Not merged.
- **Review** — the owner reviewed [pull request 24](https://github.com/jeremienunez/tacosGPU/pull/24) (#24) at `5a82d14`: every check
  passed, no blocking fault, four remarks of the third priority. He asked that the
  whole of the validation not be replayed for them.
- **Positions** — the page said that positions count only through their differences, and
  that B07 shows it. B07 shows one move of one place, for 12 tokens, within its two
  distances: the page, the scenario and the test now say that and no more. A position
  becomes a 32-bit float, so 16,777,216 and 16,777,217 share a table: B03 now holds that
  a block gives the same words at both. Sentence of `97e8c4a`, step of `7ca6fa3`.
- **Paths** — `scripts/tests/test_block_reference.py` and `scripts/model_weights.py`
  join both lists of paths of the workflow of the real model, as the review writes
  them: a change limited to one of them did not start it. Step of `2c377ec`. A new test,
  `scripts/tests/test_workflow_paths.py`, in the core workflow, holds the two lists
  against each other and against what the steps run.
- **What a token sees** — the script of `e67878e` said that it refuses a record where a
  token saw nothing of those before it, and did not. Its record gains one line, 38 in
  all: the second token through block 0 with no token before it. A record where it saw
  nothing of the first now holds one state twice, and is refused. B03 builds that line
  with the engine, wants another state than with the first token, and the same key and
  value. The test of the script holds both states, the one of the token alone by hand
  too, and shows what the refusal does not see: a third token that saw the first only.
- **Ways to add** — the sum of the review, large, minus large, small, tells `reverse`
  from `pairs`. Of the same kind: `wide_products` and `by_groups` each passed for
  `factored`; 29 sums made by hand now, and for each of the ten ways no other way and
  not the definition gives every word written for it. Sums of `0fd4d2d`.
- **Checks** — tests first, failing locally before the corrections: 4 problems for the
  paths, 7 for the script, B03 on the missing line. After them, once, on two cores:
  formatting, Clippy, the tests of the workspace with Rust 1.95 and 1.81, B07 on the
  pinned file, the script and its test under Python 3.9.25 and 3.12.16. Runs
  [51975294800](https://github.com/jeremienunez/tacosGPU/actions/runs/51975294800) and [51975381401](https://github.com/jeremienunez/tacosGPU/actions/runs/51975381401) on `5151e47`, six jobs each, and [51975381420](https://github.com/jeremienunez/tacosGPU/actions/runs/51975381420) on the real file.
  [Validation record](icm/runs/s2-block/03-validation.md#review-of-pull-request-24-ce4910c-to-5151e47).
- **Not done** — the 65 local commands and the 229 deliberate faults of the slice were
  not run again, and the tests alone were not pushed apart: the owner's word. The commit
  of the records carries `[skip ci]` for the same reason.
- **Left to the owner** — 18 modules that the scripts of the workflow of the real model
  import in chain are in neither of its lists: listing them makes it start more often.
  The `alone` line holds one token in one block; the committed record holds the rest.
- **Next** — on the owner's word, merge [pull request 25](https://github.com/jeremienunez/tacosGPU/pull/25) (#25) into
  `feature/tg-005-block`; its checks then run once on the feature branch, and the merge
  of #24 into `main` is his.

## 2026-12-26 — TG-005 third slice: one token through one block

- **Where** — branch `feature/tg-005-block`, commits `b5c0c88` to `98d2b5a` and the
  records; [pull request 24](https://github.com/jeremienunez/tacosGPU/pull/24) (#24). Not merged.
- **What** — `BlockWeights::advance` takes one token through one block: its state, its
  position, and the keys and the values of the tokens that it sees.
  `ModelWeights::write_scores` gives the scores of the output from the last state.
  `ModelConfiguration::block_working_len` counts the one working row that a block
  computes in: 22,784 values and one per visible token for the pinned model. Nothing is
  allocated; the caller owns every row. [Block page](docs/BLOCK.md).
- **One way to add** — `Q1Matrix::gemv_f32` adds its 32-bit products, column after
  column, in a 64-bit sum that is rounded once, as the attention does. It added them in
  a 32-bit sum. Q11 to Q14 did not change by one word.
- **Second writing** — `scripts/model_block.py` and four modules compute a block of the
  small model in Python, each result through an exact check, a product on whole numbers
  to the word. [The record](fixtures/block/README.md), 37 lines: 15 products, 5 rows made to tell the
  definition from ten other ways to add, six steps, two tokens at an edge, four rows of
  scores, the length of the working row.
- **On the real file** — the owner pointed to BitGPU, another reference of the project.
  `scripts/block_reference.py` records what that engine gives after the first block of
  the pinned file for 12 tokens, from three of its files, each held to its SHA-256. B07
  finds each recorded value within 0.0001 and each size within 0.0002. It holds a
  distance, not words: BitGPU adds in another order.
- **Evidence** — B01 to B06 on x86-64, native ARM64, WASM32 and Rust 1.81: "Core
  correctness" [51967101021](https://github.com/jeremienunez/tacosGPU/actions/runs/51967101021) and [51967105351](https://github.com/jeremienunez/tacosGPU/actions/runs/51967105351), six jobs each. B07 on the real file on
  both architectures: "Real model import" [51967105333](https://github.com/jeremienunez/tacosGPU/actions/runs/51967105333), the same distances to the last
  digit on both. One local run of 65 commands, the Python ones under Python 3.9.25 and
  3.12.16. 101 deliberate faults in the Rust code, 97 in the script and 31 in the script
  of the reference values, each caught. [Validation record](icm/runs/s2-block/03-validation.md).
- **Found by the faults** — the first series let faults pass, and each has its case now.
  In the Rust code, two: a sum for each group of 128 weights, the natural way to write
  the loop, and another epsilon in the output normalization; the record gained two
  written rows and the scores of a row where the epsilon weighs. In the script, eight:
  seven checks that no case held, then one other way to add that could have become
  another; the mirror of the scores refused a value before a length, and was corrected.
  In the script of the reference values, two holes of its test.
- **Measured once** — by a throwaway program, held by no test: 12 tokens through the 28
  blocks of the pinned file give every score within 0.00004 of the one that BitGPU
  recorded, with the same five highest tokens. 117 seconds on one core: about 10
  seconds for one token.
- **The owner's** — the record of B07 derives from a repository under the MIT licence;
  its page names the source, the revision and the licence, and the licence of this
  project is not chosen. The workflow of the real model fetches three files of that
  repository at a pinned revision. B07 is one scenario more than the scope. The other
  decisions are in the [delivery record](icm/runs/s2-block/04-delivery.md).
- **Limits** — a block is not a model: nothing chains the 28 blocks in a test, keeps the
  keys and the values of a text or cuts a text into tokens. B07 is one block, 12 tokens,
  a distance. Nothing is compared with the reference runtime. No device, no browser.
- **Next** — once pull request 24 is merged, cut `feature/tg-005-tokenizer` from `main`
  and scope the fourth slice of TG-005: the tokenizer of the pinned model, held against
  the token ids of the reference run.

## 2026-12-26 — TG-005 second slice merged

- **Merged** — [pull request 23](https://github.com/jeremienunez/tacosGPU/pull/23) (#23), the correction of the owner's two reviews,
  into `feature/tg-005-model-weights` as `3f03fc1`, on the owner's word; then
  [pull request 22](https://github.com/jeremienunez/tacosGPU/pull/22) (#22) into `main` as `3a43ec7`, by the owner.
- **Between the two** — the validations of pull request 22 were run again on `3f03fc1`:
  "Core correctness" [51943614020](https://github.com/jeremienunez/tacosGPU/actions/runs/51943614020) and [51943617604](https://github.com/jeremienunez/tacosGPU/actions/runs/51943617604), six jobs each, "Real model import"
  [51943617578](https://github.com/jeremienunez/tacosGPU/actions/runs/51943617578), and one full local run of 52 commands, the Python ones under Python 3.9.25
  and 3.12.16, all passed. V01 to V03 pass on x86-64, on native ARM64, as WASM32 and with
  Rust 1.81; V04, R05, M08 and G01 on the real file on both architectures; the record of
  the small weights is found again on both Linux runners, 60 lines.
- **On `main`** — "Core correctness" [51947846318](https://github.com/jeremienunez/tacosGPU/actions/runs/51947846318), six jobs passed, and "Real model import"
  [51947846316](https://github.com/jeremienunez/tacosGPU/actions/runs/51947846316). The tree is the tree that was validated.
- **Recorded here** — in the first commit of the next branch, as after each merge: no
  commit was made on the feature branch while it was under review.
- **TG-005** — its second slice is merged: the weights of a model, as the views that the
  operators read, each checked once at reading. Nothing is computed with them yet.
- **Still the owner's** — the ceiling of the Python script counts values, not bytes of
  memory; the script prints `Weights of the small model` for any manifest. The decisions
  listed in pull requests 22 and 23 stay as delivered.
- **Next** — scope the third slice of TG-005 on `feature/tg-005-block`: one block on one
  token, with the product of a table through its view and a second writing of that
  product in Python.

## 2026-12-26 — TG-005 second slice: review of pull request 23

- **Where** — [pull request 23](https://github.com/jeremienunez/tacosGPU/pull/23) (#23), the same branch
  `correction/tg-005-model-weights/pr-22`, commits `8b13c68` to `6c25fec` and the
  records. Not merged at this commit: the owner gave his word for the merge, with the
  points below to do before it.
- **Why** — the owner reviewed #23 at `9276f5c`. The case of `--check` for the pinned
  model gave the committed record to the script and then looked at another path: it held
  nothing about the record that is checked. The largest count of tokens that I gave,
  2^55 − 1, holds for one embedding width. The description lacked the commit that it
  corrects.
- **Done as written** — `8b13c68`: the case is `(BONSAI, "--check", record,
  RECORD.read_bytes())`, a copy of the record that must keep its bytes. `6c25fec`:
  `for an embedding width of 256`; a width of 128 lets 2^56 − 1 tokens through. The
  description of #23 starts with: fixes the memory exhaustion introduced in `e304017`,
  reviewed in #22 at `fe5b72e`.
- **Of the same kind** — `71d5f95`, in a commit of its own: the check against a manifest
  far too long gave the committed record too; it checks the copy and requires its bytes.
- **Evidence** — "Core correctness" [51942567934](https://github.com/jeremienunez/tacosGPU/actions/runs/51942567934) and [51942572420](https://github.com/jeremienunez/tacosGPU/actions/runs/51942572420) on `6c25fec`, six
  jobs each; the test under Python 3.9.25, 3.12.16 and, in CI, 3.12.3. Two deliberate
  faults, a refused check that empties its record: reported by the case of the review;
  with the test as it was, they emptied the committed record of the copy.
  [Validation record](icm/runs/s2-model-weights/03-validation.md), section "Review of pull request 23".
- **No change** — to the script, the crate, the scenarios, the workflows or the fixtures.
- **Next** — merge #23 into the feature branch on the owner's word, then run the
  validations of #22 again there.

## 2026-12-26 — TG-005 second slice, review of pull request 22: a ceiling for the Python script

- **Where** — branch `correction/tg-005-model-weights/pr-22`, cut from the feature
  branch at `fe5b72e`, commits `e351646` to `7c4ee4b` and the records;
  [pull request 23](https://github.com/jeremienunez/tacosGPU/pull/23) (#23) into `feature/tg-005-model-weights`. Not merged.
- **The review** — the owner's, on #22 at `fe5b72e`: `scripts/model_weights.py --manifest`,
  written in `e304017`, took any manifest that the configuration accepts, and the
  manifest of the pinned model made the script draw weights until the memory was
  exhausted. Reproduced first, with 48 MiB: `MemoryError` after 27 to 50 seconds.
- **Corrected as written** — the script counts the values of the tensors and refuses a
  model of more than 2,000,000 before anything of its file is asked for:
  `model exceeds oracle limit of 2000000 values`, and no record is written. The pinned
  model holds 1,720,028,160 values and is refused in about a second; the small model
  holds 1,313,536 and its record is found again.
- **Tests first** — alone in `e351646`, 9 problems in [run 51935591578](https://github.com/jeremienunez/tacosGPU/actions/runs/51935591578) on both
  runners. They hold the two counts, the refusal before the file is started, a model of
  exactly 2,000,000 values recorded whole, 128 values less and more, the ceiling moved
  to one value under a model, and no record written or overwritten.
- **Of the same kind** — in a commit of its own: a manifest of 10^15 tokens, and of the
  most tokens that the configuration lets through for an embedding width of 256,
  2^55 − 1, refused the same way with 48 MiB.
- **Evidence** — "Core correctness" [51937247977](https://github.com/jeremienunez/tacosGPU/actions/runs/51937247977) and [51937254079](https://github.com/jeremienunez/tacosGPU/actions/runs/51937254079) on `7c4ee4b`, six
  jobs each; the test under Python 3.9.25, 3.12.16 and, in CI, 3.12.3. 17 deliberate
  faults in the script, each caught; the first one showed a fault of my test, corrected
  in `7c4ee4b`. [Validation record](icm/runs/s2-model-weights/03-validation.md), section "Review of pull request 22".
- **No change** — to the crate, the scenarios, the workflows or the fixtures.
- **The owner's** — the ceiling counts values, not bytes: a model at the ceiling took up
  to 74 MiB, measured once, and with less memory the script still ends on the memory
  error of Python. Merging #23 into the feature branch.
- **Next** — on the owner's word, merge #23 into the feature branch and run the
  validations of #22 again there.

## 2026-12-26 — TG-005 second slice: the weights of a model, as views

- **Where** — branch `feature/tg-005-model-weights`, commits `5a02c96` to `78eecb4` and
  the records; [pull request 22](https://github.com/jeremienunez/tacosGPU/pull/22) (#22). Not merged.
- **What** — `ModelWeights::read` reads the configuration of a file, then gives each of
  its tables and gains as a view: a table as the `Q1Matrix` that the lookup of tokens
  takes, gains as `Gains`, written into a row of the caller. `block(N)` gives the 7
  tables and the 4 gains of a block, each under the name of what it does. Nothing is
  copied. [Weights page](docs/WEIGHTS.md).
- **Checked once, at reading** — every payload whole in the bytes given, then every
  scale and every gain a finite number. Refusals in this order: those of the
  configuration, `TensorTruncated`, `TensorNotFinite`; the last two name the first
  tensor at fault in the order in which a block uses its weights.
- **Second writing** — `scripts/weights_file.py` writes the file of the small model, one
  seed per tensor; `scripts/model_weights.py` reads it back with the independent reader
  and writes [the record](fixtures/weights/README.md), 60 lines. The small file is not committed.
- **Evidence** — V01 to V03 on x86-64, native ARM64, WASM32 and Rust 1.81: "Core
  correctness" [51868781586](https://github.com/jeremienunez/tacosGPU/actions/runs/51868781586) and [51868867030](https://github.com/jeremienunez/tacosGPU/actions/runs/51868867030), six jobs each. V04 on the real file on
  both architectures: "Real model import" [51868866991](https://github.com/jeremienunez/tacosGPU/actions/runs/51868866991): 197 tables and 113 gains, every
  weight and every gain with the checksum of the reference manifest. One local run of 52
  commands, the Python ones under Python 3.9.25 and 3.12.16. 39 deliberate faults in the
  Rust code and 42 in the script, each caught. [Validation record](icm/runs/s2-model-weights/03-validation.md).
- **Found by the faults** — two controls that no file could reach. The bound of `block`
  is removed; the length check of the view built inside the crate is kept, with the
  first unit test of the core.
- **Measured once** — on the pinned file, on the development machine: 61 ms to read the
  weights, 0.2 ms to ask for the 28 blocks, 32 ms with a second walk of the scales.
- **The owner's** — two slices where the TODO had one; finite but unlikely values
  accepted; gains written into a row that is not yet in the memory plan; a unit test in
  the core; the decisions of the [scope gate](icm/runs/s2-model-weights/01-scope.check.md).
- **Limits** — no table is multiplied through its view; one real file; the Python check
  of the normalization is a distance; no device, no browser.
- **Next** — once pull request 22 is merged, cut `feature/tg-005-block` from `main` and
  scope the third slice of TG-005: one block on one token, with the product of a table
  through its view and a second writing of that product in Python.

## 2026-12-25 — TG-005 first slice merged

- **Merged** — [pull request 21](https://github.com/jeremienunez/tacosGPU/pull/21) (#21), the correction of the owner's two reviews,
  into `feature/tg-005-model-configuration` as `62140a2`, on the owner's word; then
  [pull request 20](https://github.com/jeremienunez/tacosGPU/pull/20) (#20) into `main` as `0ca192e`, by the owner.
- **Between the two** — the validations of pull request 20 were run again on `62140a2`:
  "Core correctness" [51851862853](https://github.com/jeremienunez/tacosGPU/actions/runs/51851862853) and [51851866793](https://github.com/jeremienunez/tacosGPU/actions/runs/51851866793), six jobs each, "Real model import"
  [51851866789](https://github.com/jeremienunez/tacosGPU/actions/runs/51851866789), and one full local run of 41 commands, the Python ones under Python 3.9.25
  and 3.12.16, all passed. R01 to R04 pass on x86-64, on native ARM64, as WASM32 and with
  Rust 1.81; R05, M08 and G01 on the real file on both architectures; both records are
  found again on both Linux runners, 38 lines each.
- **On `main`** — "Core correctness" [51859772440](https://github.com/jeremienunez/tacosGPU/actions/runs/51859772440), six jobs passed, and "Real model import"
  [51859772486](https://github.com/jeremienunez/tacosGPU/actions/runs/51859772486). The tree is the tree that was validated.
- **Recorded here** — in the first commit of the next branch, as after each merge: no
  commit was made on the feature branch while it was under review.
- **TG-005** — its first slice is merged: the configuration of a model, read from the
  directory of its file. No weight is read by it.
- **Still the owner's** — the value of 256 for the limit of the script; what a manifest
  states that no script reads; two merged tools outside the slice,
  `scripts/model_reference.py` and `scripts/reference_outputs.py`, that look at a file
  more than once. The decisions listed in pull requests 20 and 21 stay as delivered.
- **Next** — scope the second slice of TG-005 on `feature/tg-005-model-weights`: the
  weights of the file, as the views that the operators read. The block on one token
  follows.

## 2026-12-25 — TG-005 first slice: review of pull request 21

- **Where** — [pull request 21](https://github.com/jeremienunez/tacosGPU/pull/21) (#21), the same branch
  `correction/tg-005-model-configuration/pr-20`, commits `822487c` to `04c00b7` and the
  records. Not merged at this commit: the owner gave his word for the merge, with the
  points below to do before it.
- **Why** — the owner reviewed #21. The script opened the manifest twice, for its lines
  and then for its header line: with the file replaced in between, the lines of one
  version were held against the header of another. A first version that states version
  2 and a second that gives 1,020 bytes to a gain of 256 values are each refused alone,
  and together gave the 38 lines of the small model. He also asked that #21 be named in
  the TODO, the changelog and the ICM, and that R03 and R04 of the BDD matrix point to
  the run of their new cases.
- **Corrected as written** — `0ff0011`: `lines()` reads the manifest once and gives its
  lines to `read_manifest(path, *, lines=None)`, then to `header_counts`.
  `model_memory.py` stays 199 lines long; the memory script reads as before.
- **Test first** — `822487c`, pushed alone: the test replaces the file as soon as it is
  opened and counts the openings. Runs [51849199203](https://github.com/jeremienunez/tacosGPU/actions/runs/51849199203) and [51849203331](https://github.com/jeremienunez/tacosGPU/actions/runs/51849203331) failed on
  x86-64 and on native ARM64 with "2 problems".
- **Of the same kind** (a commit of its own) — `04c00b7`: an empty file replaced by the
  small manifest answers as an empty file, which holds `lines is None` in the parser.
- **Evidence** — "Core correctness" [51849991774](https://github.com/jeremienunez/tacosGPU/actions/runs/51849991774) and [51849995450](https://github.com/jeremienunez/tacosGPU/actions/runs/51849995450) on `04c00b7`, six jobs
  each, and "Real model import" [51849995443](https://github.com/jeremienunez/tacosGPU/actions/runs/51849995443) on both architectures. Four faults in the
  correction, one at a time on a throwaway copy: each makes the test fail, the last one
  through the case of `04c00b7` alone. Both records are the committed ones under Python
  3.9.25 and 3.12.16. Details in the [validation record](icm/runs/s2-model-configuration/03-validation.md), section "Review of pull
  request 21".
- **Records** — #21 is named in the TODO, the active item and the three records of the
  run; R03 and R04 of the BDD matrix point to run 51849995450.
- **Left to the owner** — two merged tools outside this slice look at a file more than
  once: `scripts/model_reference.py` (the directory of the model, its hash, its length)
  and `scripts/reference_outputs.py` (the logits of a run, read and then hashed).
- **Limits** — the test replaces the file from inside the process of the script. The
  whole list of local commands was not run again on this tree: it runs again on the
  feature branch after the merge. As before: no weight is read, nothing is computed
  with a configuration, no speed, no browser, no device.
- **Next** — merge pull request 21 into the feature branch on the owner's word, then run
  the validations of pull request 20 again there.

## 2026-12-25 — TG-005 first slice: correction of pull request 20

- **Where** — [pull request 21](https://github.com/jeremienunez/tacosGPU/pull/21), branch `correction/tg-005-model-configuration/pr-20`, cut
  from the feature branch at `cc9b39f` and aimed at it. Not merged: merging is the
  owner's decision.
- **Why** — the owner reviewed [pull request 20](https://github.com/jeremienunez/tacosGPU/pull/20) at `cc9b39f`: no blocking fault in the
  Rust engine, one P2 and three P3 in the Python validation. The script wrote the 38
  lines of a configuration for a manifest whose file the reader refuses: a feed-forward
  of 513 values gives a 1-bit table rows that are not whole blocks. It read neither the
  bytes nor the blocks of a tensor: 0 bytes or 11 blocks for a table of 10 blocks
  passed. It read `STRING:5` and `STRING:5:0:00000000` as a list of five tokens. And in
  the parser that it shares with the memory script, a field `kind=Q1_0` replaced the
  declared type of a tensor.
- **Corrected as written** — `2901c47`: the census requires of each tensor fewer than
  2^63 values, rows of whole blocks for a 1-bit table, its blocks and its bytes.
  `8ba7af6`: the list of tokens is four fields, a checksum of 8 hexadecimal digits and
  at least 8 bytes for each text. `b3d4dcf`: a tensor line that gives `kind`, `bytes`
  or `dims` again is refused.
- **Optional remarks, both done** — `3095c37`: the search for an unread key takes the
  names from the index of the reader and reads no value, where it walked the 303,056
  texts of the tokenizer; reading the configuration of the pinned directory takes
  9.4 ms where it took 24.4 ms, release build on one x86-64 virtual machine. R03 first
  gained two cases where the first unread key by name is not the first of the file
  (`aef53f5`). `860a1b9`: the script writes no record for a head of over 256 values,
  twice the head of the pinned model; 1024 values took 142 seconds here.
- **Of the same kind** (commits of their own) — `612203e`: a field after the sixth
  given twice, as in `blocks=11 blocks=10`, is refused. `a59283c` and `86da647`: the
  header line of a manifest is required once, each field once, with version 3 and the
  count of pairs, of tensors and of bytes that the other lines hold; the script read
  nothing of it. `8e01ccc`: R04 requires of the reader what the script now supposes of
  it, three models with a row off a multiple of 128 refused and three moved to another
  multiple read. The test of the script writes whole models from their figures: the 216
  that the review counts are accepted, and refused with one row off.
- **Tests first** — three commits of tests alone, each pushed as the head of the
  branch: `088e448`, [run 51822607158](https://github.com/jeremienunez/tacosGPU/actions/runs/51822607158), "258 problems"; `9613bbb`, [run 51822665402](https://github.com/jeremienunez/tacosGPU/actions/runs/51822665402), at the
  test of the memory script; `a59283c`, [run 51826892860](https://github.com/jeremienunez/tacosGPU/actions/runs/51826892860), "31 problems". Each failed on
  x86-64 and on native ARM64 with Python 3.12.3.
- **Evidence** — "Core correctness" [51833421751](https://github.com/jeremienunez/tacosGPU/actions/runs/51833421751) and [51833426965](https://github.com/jeremienunez/tacosGPU/actions/runs/51833426965) on `1647433`, six jobs
  each, and "Real model import" [51833426918](https://github.com/jeremienunez/tacosGPU/actions/runs/51833426918) on both architectures; the three had
  passed on `036b5cc` and on `8bd2eb1` too. 41 faults in the corrected scripts and 9 in the Rust code, one at
  a time on throwaway copies: each makes a test fail. With the header line compared, a
  size wrong alone was refused twice, so `8bd2eb1` adds three cases where the header
  follows the size and the census alone refuses.
  One local run of 41 commands on the tree of `036b5cc`, the Python ones under Python
  3.9.25 and 3.12.16: 40 passed, and `git diff --check` stopped on a blank line at the
  end of a record that was being written; it passes since. Both records are the
  committed ones, 38 lines each; no check of the engine is added or removed. 57 mapped
  tests, 12 planned, 69 in total.
  Details in the [validation record](icm/runs/s2-model-configuration/03-validation.md), section "Review of pull request 20".
- **Why it was not seen** — the census compared the type and the dimensions of a tensor
  with the keys and read nothing else of a line. Every manifest of the test was a kept
  manifest altered at one place, where sizes that follow each other cannot be tried,
  and each fault of the series removed a control that existed. The rule of the rows had
  been met in the Rust tests and was not carried to the script. Two faults of mine were
  found on the way and corrected in the open: an assertion of the first tests that
  reported a record whatever the script did (`e9c1517`), and a change of the test made
  for a wrong reason and taken back (`5ff5983`, `1647433`).
- **Left to the owner** — the value of 256 for the limit of the script. What no script
  reads of a manifest: the position of each tensor, and in the header line the
  alignment, the place of the data and the length of the file. The bytes and the
  dimensions of a tensor are read as Python reads a number, `+180` for 180, and a field
  without `=` stops the parser on an error of Python: closing either belongs to the
  shared parser, in a file of 199 lines. The lookup of the list of tokens in the
  reader, 9.1 ms here.
- **Limits** — nothing was measured on an ARM device: the remark on the search asks
  for it, and the hosted ARM64 runner reports R05 at 0.02 s before and after, which
  shows nothing. The faults, the times and the probe are one-time local runs on copies.
  The 216 models are manifests: no file stands behind them. As before: no weight is
  read, nothing is computed with a configuration, no value of the reference runtime, no
  speed, no browser, no device.
- **Next** — the owner reviews pull request 21. Once it is merged into the feature
  branch, run the validations of pull request 20 again there.

## 2026-12-25 — TG-005 first slice: the configuration of a model, read from its file

- **Proposed** — [pull request 20](https://github.com/jeremienunez/tacosGPU/pull/20), branch `feature/tg-005-model-configuration`, cut
  from `main` at `9c958b6`. Not merged: merging is the owner's decision.
- **Delta** — the core gains `ModelConfiguration` in [model/](crates/tacosgpu-core/src/model/), five files: what the
  file of a dense Qwen3 fixes about the computation, read once from its directory before
  any weight. Its figures, the plan of its attention, the plan of its positions, and a
  census of the 13 sorts of tensors that a block needs, each stored as the engine reads
  it. `ModelRefusal` gains five variants; the memory plan and the configuration read
  the seven figures that they share with one code, and the memory plan returns and
  refuses what it did. No dependency, no `unsafe`, no allocation. Scenarios R01 to R05 in [configuration.feature](features/configuration.feature); 57 mapped tests, 12
  planned, 69 in total. [Configuration page](docs/CONFIGURATION.md).
- **A second writing** — [model_configuration.py](scripts/model_configuration.py) and [model_census.py](scripts/model_census.py), with no
  code of the crate, write for a model a record of 38 lines: its keys, its sorts of
  tensors, and what its configuration must give. Two records: the pinned model, from the
  manifest of the reference reader, and a [small model](fixtures/configuration/README.md) kept by hand, with a
  different size in each place. The Rust tests build a directory from a record and must
  find its lines. CI reproduces both records on both Linux runners.
- **What the pinned file fixes** — 28 blocks, width 2,048, 16 heads on 8 of 128 values,
  feed-forward 6,144, 151,669 tokens, context 32,768, epsilon `358637bd`, scale
  `3db504f3`, positions extended by 4 past 8,192; 310 tensors, all read.
- **Evidence** — on `8d81e36`, "Core correctness" [51815592369](https://github.com/jeremienunez/tacosGPU/actions/runs/51815592369) and [51815626727](https://github.com/jeremienunez/tacosGPU/actions/runs/51815626727), six
  jobs each: R01 to R04 pass on x86-64, on native ARM64, as WASM32 under Node.js and with
  Rust 1.81. "Real model import" [51815626743](https://github.com/jeremienunez/tacosGPU/actions/runs/51815626743): R05 passes on the real file on x86-64
  and native ARM64, and fails when asked to run without it. One local run of 41
  commands, the Python ones under Python 3.9.25 and 3.12.16: 40 passed, and the check of
  the ICM records stopped on a link to a record that was not written yet; it passes
  since. Details in the
  [validation record](icm/runs/s2-model-configuration/03-validation.md).
- **Deliberate faults** — 67 in the Rust code, one at a time: 66 make a scenario fail on
  a 64-bit machine; the last one, an overflow reported under another name, changes
  nothing there and makes R03 fail as 32-bit WebAssembly. 53 in the script: 52 make its
  test fail; the last one changes nothing, and the test aims a value at it. Queries as
  wide as the model and an output projection with its dimensions swapped pass on the
  pinned figures and fail on the small model: that is what the small model is for.
- **Found on the way** — a sentence of the code that was wrong (the configuration never
  gives `ContextOutOfRange`); a part of a control of the script without a refusal of its
  own; a part of a check implied by a later one, removed; a line of R04 that said more
  than its test; four sentences of the page that no test shows, removed; the accepted
  edges were not tried in the script, eight are now written. A first run of the faults
  in the script was wrong in places, because Python kept the compiled form of a faulty
  file: seen on the copy without a fault, and run again from the start.
- **One difference between the two writings, stated** — with an extension, the script
  refuses a frequency base one float over 1, which the crate reads: the exact check of
  the plan of the positions cannot hold it, a [limit of that oracle](docs/POSITIONS.md#limits). Both tests hold
  that base.
- **Decisions left to the owner** — every key required, the defaults of the reference
  runtime not reproduced; only the `yarn` extension; a key of the `qwen3.` or `prism.`
  family, or a tensor, that the engine does not read gives no configuration; the
  figures of a configuration cannot be written by hand; five more refusals in the type
  of the memory plan; the tensors judged after the keys. The nine decisions are in the
  [scope gate](icm/runs/s2-model-configuration/01-scope.check.md).
- **Limits** — nothing is computed with a configuration yet and no weight is read; one
  real file; both writings come from the same reading of the reference source; WASM32
  runs under Node.js, not in a browser; the series of faults and the comparison at the
  edges are one-time local runs.
- **Next** — the owner reviews pull request 20. After its merge, scope the second slice
  of TG-005: the block that puts the operators together with the weights of the file.

## 2026-12-25 — TG-004 third slice merged

- **Merged** — [pull request 19](https://github.com/jeremienunez/tacosGPU/pull/19), the correction of the owner's review, into
  `feature/tg-004-attention` as `9309be4`, on the owner's word; then
  [pull request 18](https://github.com/jeremienunez/tacosGPU/pull/18) into `main` as `9c958b6`, by the owner.
- **Between the two** — the validations of pull request 18 were run again on `9309be4`:
  "Core correctness" [51804684598](https://github.com/jeremienunez/tacosGPU/actions/runs/51804684598) and [51804688751](https://github.com/jeremienunez/tacosGPU/actions/runs/51804688751), six jobs each, and one full
  local run of 29 commands, the Python ones under Python 3.9.25 and 3.12.16. C01 to C06
  pass on x86-64, on native ARM64, as WASM32 and with Rust 1.81; the three oracles find
  their lines on both Linux runners, 137, 268 and 54.
- **On `main`** — [51807071939](https://github.com/jeremienunez/tacosGPU/actions/runs/51807071939), six jobs passed. The tree is the tree that was
  validated.
- **Recorded here** — in the first commit of the next branch, as after each merge: no
  commit was made on the feature branch while it was under review.
- **TG-004** — its three slices are merged: the operators on one row, the embedding
  lookup and the rotary positions, the grouped-query attention. No model file is read
  by them yet.
- **Still the owner's** — the second writing of the positions rounds the size of a head
  twice, in three places. It changes a plan only for a head past 2^54 values with an
  extension, for which no table can be written and which its exact check already
  refuses. The decisions listed in pull request 18 stay as delivered.
- **Next** — scope the first slice of TG-005 on `feature/tg-005-model-configuration`:
  what the pinned model fixes for these operators, read from its file.

## 2026-12-25 — TG-004 third slice: correction of pull request 18

- **Where** — [pull request 19](https://github.com/jeremienunez/tacosGPU/pull/19), branch `correction/tg-004-attention/pr-18`, cut from the
  feature branch at `618ab92` and aimed at it. Not merged: merging is the owner's
  decision.
- **Why** — the owner reviewed [pull request 18](https://github.com/jeremienunez/tacosGPU/pull/18) at `618ab92`: one P2 and two P3. The test
  of the mask of the reference added its exponentials with `sum()`, which keeps what
  each addition loses from Python 3.12 on: `3f1fa01e` for `3f1fa01f` on the case of the
  review, a difference that does not exist. The second writing rounded the size of a
  head twice: scale `323504f3` for `323504f2` with 2^53 + 2^29 + 1 values. The page did
  not say that the mask gives the words of the visible rows only for finite scores.
- **Corrected as written** — `d03b207`: the exponentials added one by one. `8c8a40e`:
  the size rounded once, on whole numbers. `5783332`: the paragraph of the
  [attention page](docs/ATTENTION.md).
- **Of the same kind** (commits of their own) — `3591d6e`: the sentence of the page in
  the test, a hidden score of plus infinity whose shares are NaN under the mask.
  `8c37580`: each part of the rounding on ten heads around 2^53 and up to 2^64 - 1, and
  480 heads around half way. `208d17d`: the regression of the mask also under
  `math.fsum`, so that it bites on every Python. `227831d`: the head of the review in
  C01, on 64-bit machines. `6993a8d`: the page says that the size is rounded once.
  `664f898`: CI prints the version of Python.
- **Tests first** — `3987fc7`, pushed with `664f898` alone: [run 51798497248](https://github.com/jeremienunez/tacosGPU/actions/runs/51798497248) failed on
  x86-64 and native ARM64, Python 3.12.3, at the test of the oracle, on the line of the
  mask. The test stops at its first failure: the regression of the rounding fails with
  Python 3.9.25 on the same commit, and with both Pythons once the first correction is
  applied.
- **Evidence** — "Core correctness" [51802533036](https://github.com/jeremienunez/tacosGPU/actions/runs/51802533036) and [51802952428](https://github.com/jeremienunez/tacosGPU/actions/runs/51802952428) on `227831d`, six jobs
  each. 15 faults in the corrected Python code, run under Python 3.9.25 and 3.12.16: the
  30 runs fail the test. `head as f64 as f32` in the crate fails C01. 52,289 sizes of a
  head up to 64 bits: the exact check refused 918 from the second writing of `618ab92`
  and refuses none now. The fixture, 54 lines, is written the same with both Pythons;
  the crate's source did not change. 52 mapped tests, 12 planned, 64 in total. Details
  in the [validation record](icm/runs/s2-attention/03-validation.md), section "Review of pull request 18".
- **Why it was not seen** — the slice was written with Python 3.9, whose `sum()` adds
  one by one, and none of the 6,247 values that CI compared with Python 3.12 differed.
  The sweep of sizes drew them at random: two roundings give another float only past
  2^53 and within one value of half way between two 32-bit floats. The Python oracles
  and their tests are now run under both Pythons before a slice is proposed, and a
  sweep holds the values next to half way.
- **Left to the owner** — the second writing of the positions rounds the size of a head
  the same way, in three places. It changes a plan only for a head past 2^54 values with
  an extension, for which no table can be written and which its exact check already
  refuses. Not changed here: it belongs to the slice merged through pull request 16.
- **Limits** — the faults and the sizes are one-time local runs on copies: CI holds the
  cases that they produced, not the series. The part of C01 on sizes past 2^53 runs on
  64-bit machines only. As before: no model file, no value of the reference runtime, no
  speed, no browser, no device.
- **Next** — the owner reviews pull request 19. Once it is merged into the feature
  branch, run the validations of pull request 18 again there.

## 2026-12-25 — TG-004 third slice: the grouped-query attention

- **Proposed** — [pull request 18](https://github.com/jeremienunez/tacosGPU/pull/18), branch `feature/tg-004-attention`, cut from `main`
  at `a8f4606`. Not merged: merging is the owner's decision.
- **Delta** — the core gains `GroupedAttention` in [attention/](crates/tacosgpu-core/src/attention/): the
  shape that a model fixes about its heads and the scale of its scores, `write_shares`
  for one head, `attend` for every head. No new error, no dependency, no `unsafe`, no
  allocation. A third Python oracle of four files writes all of it again from the
  [attention page](docs/ATTENTION.md) and records the expected 32-bit words in
  [fixtures/attention/](fixtures/attention/README.md), 54 lines. CI runs it on both Linux runners.
  Scenarios C01 to C06 in [attention.feature](features/attention.feature); 52 mapped tests, 12 planned,
  64 in total.
- **The model's heads** — 16 heads of queries read 8 heads of keys and values of 128
  values, two by two and in order. The scale is `3db504f3`. A token sees the rows that
  the caller gives; the mask of the reference runtime gives the same words.
- **Evidence** — "Core correctness" [51788325038](https://github.com/jeremienunez/tacosGPU/actions/runs/51788325038) and [51788412675](https://github.com/jeremienunez/tacosGPU/actions/runs/51788412675) on `f5ebccd`, six
  jobs each: C01 to C06 pass on x86-64, on native ARM64, as WASM32 under Node.js and with
  Rust 1.81, and the oracle writes the same 54 lines on both Linux runners. The first
  Rust run found every word with no change on either side. Details in the
  [validation record](icm/runs/s2-attention/03-validation.md).
- **Deliberate faults** — 88 in the Rust code and the fixture, one at a time: each makes
  a scenario fail. 103 in the second writing, the exact checks and the program: each
  makes the test of the oracle fail. With the fixture written again for the 40 of the
  second writing: 16 stopped, 24 that change no line, none written with other lines.
- **Right results at the edges** — 16,466 inputs given to the second writing, then to
  the exact checks: none refused. Before that, the check refused the right scale of a
  head of 17,236,289 values: it required 1.5 steps of every head, where the page states
  it up to 16,777,216. Corrected; that head is in the fixture.
- **Found on the way** — no case pinned the order of the additions (four added); the
  root of the inverse gave the same scales (heads of 6 and 7 values added); no value
  told the inverse of the sum of a softmax rounded twice from rounded once (one found by
  a search over 8,589,934,592 pairs of scores, and added); two controls of the exact
  checks were implied by a later one (removed, wrong values aimed at the ones that
  remain); two shares can add up to 1.00000006, and a result then leaves the 32-bit
  range (refused, in C06).
- **Decisions left to the owner** — the scalar code of the reference runtime as the
  definition, not the vector code of its builds; one token at a time, on rows that the
  caller gives; `write_shares` public; every given value finite, also in a head that a
  call does not read; no distance stated for the scale past 16,777,216 values; the
  exponentials and the normalization keep the distance checks of the first slice.
- **Limits** — no model file is read and no value of the reference runtime is compared;
  no speed is measured; WASM32 runs under Node.js, not in a browser; the searches, the
  edge inputs and the series of faults are one-time local runs.
- **Next** — the owner reviews pull request 18. After its merge, scope TG-005: the
  configuration of the pinned model and the block that puts these operators together.

## 2026-12-25 — TG-004 second slice merged

- **Merged** — [pull request 17](https://github.com/jeremienunez/tacosGPU/pull/17), the correction of the owner's review, into
  `feature/tg-004-embedding-rope` as `d46cc55`, on the owner's word; then
  [pull request 16](https://github.com/jeremienunez/tacosGPU/pull/16) into `main` as `a8f4606`, by the owner.
- **Between the two** — the validations of pull request 16 were run again on `d46cc55`:
  "Core correctness" [51773725607](https://github.com/jeremienunez/tacosGPU/actions/runs/51773725607) and [51773730204](https://github.com/jeremienunez/tacosGPU/actions/runs/51773730204), six jobs each, and one full
  local run of 21 commands. P01 to P07 pass on x86-64, on native ARM64, as WASM32 and
  with Rust 1.81; both oracles write the same lines on both Linux runners, 137 and 268.
- **On `main`** — [51775021335](https://github.com/jeremienunez/tacosGPU/actions/runs/51775021335), six jobs passed. The tree is the tree that was
  validated. That run was not listed for some minutes after the merge, so a second one
  was started by hand: [51775980700](https://github.com/jeremienunez/tacosGPU/actions/runs/51775980700), six jobs passed too.
- **Recorded here** — in the first commit of the next branch, as after each merge: no
  commit was made on the feature branch while it was under review.
- **Still the owner's** — with an extension and a base within 64 words of 1, the oracle
  of the positions refuses the plan of its second writing on the pairs where the speed
  changes. No table depends on them and no plan of the fixture is concerned.
- **Next** — scope the third slice of TG-004 on `feature/tg-004-attention`: grouped-query
  attention.

## 2026-12-25 — TG-004 second slice: correction of pull request 16

- **Where** — [pull request 17](https://github.com/jeremienunez/tacosGPU/pull/17), branch `correction/tg-004-embedding-rope/pr-16`, cut from
  the feature branch at `ca12db9` and aimed at it. Not merged: merging is the owner's
  decision.
- **Why** — the owner reviewed [pull request 16](https://github.com/jeremienunez/tacosGPU/pull/16) at `ca12db9`: two P3. The exact check of
  the oracle refused a step between pairs of exactly 1, the right step for a base one
  word over 1 and a head of 8. P07 tried a result out of the 32-bit range in the first
  value of a pair only.
- **Corrected as written** — `3db4b8c`: the step is required in `0 < step <= 1`, and
  the comparison of words that follows still decides. `0754e44`: the case of the
  review in P07, two values of the largest float with a table of `1, 1`, and the same
  case in the test of the second writing.
- **Of the same kind** (commits of their own) — `1638cf4`: a second result out of range
  late, in the last pair of the second row. `ed95faa`: the plan of the review in P03,
  with the words that the second writing gives for it. `e11d5b7`: three parts of the
  exact checks that had no test.
- **Tests first** — `0754e44`, pushed alone: [run 51766377252](https://github.com/jeremienunez/tacosGPU/actions/runs/51766377252) failed on x86-64 and native
  ARM64 at the test of the oracle, "plan: step 1.0 is 0.49999996274710035 steps away".
  The case of the rotation passes on the reviewed code; a deliberate fault passes the
  earlier tests and fails it.
- **Evidence** — "Core correctness" [51771092396](https://github.com/jeremienunez/tacosGPU/actions/runs/51771092396) and [51771101152](https://github.com/jeremienunez/tacosGPU/actions/runs/51771101152) on `e11d5b7`, six jobs
  each. 53 single parts were removed from the compound controls of the Rust code, of
  the second writing and of the exact checks: 43 now fail a test, 10 change nothing
  that was tried. The fixture, 268 lines, and the crate's source did not change. 46
  mapped tests, 12 planned, 58 in total. Details in the
  [validation record](icm/runs/s2-embedding-rope/03-validation.md), section "Review of pull request 16".
- **Left to the owner** — with an extension and a base within 64 words of 1, the oracle
  still refuses the plan of the second writing: a pair where the speed changes, counted
  in millions, is not the whole number of exact arithmetic. 115 plans of 495 tried, the
  plan of the review with an extension among them. No table depends on that pair and
  no plan of the fixture is concerned. Stated in the limits of the
  [positions page](docs/POSITIONS.md).
- **Limits** — the series of faults and the 495 plans are one-time local runs on a
  copy. As before: no model file, no value of the reference runtime, no speed, no
  browser, no device.
- **Next** — the owner reviews pull request 17. Once it is merged into the feature
  branch, run the validations of pull request 16 again there.

## 2026-12-24 — TG-004 second slice: the embedding lookup and the rotary positions

- **Proposed** — [pull request 16](https://github.com/jeremienunez/tacosGPU/pull/16), branch `feature/tg-004-embedding-rope`, cut from
  `main` at `f041b0b`. Not merged: merging is the owner's decision.
- **Delta** — the core gains `ln_f32`, `sin_f32` and `cos_f32` in
  [elementary/](crates/tacosgpu-core/src/elementary/); `RotaryPositions`, its plan and `write_table` in
  [positions/](crates/tacosgpu-core/src/positions/); `rope_f32` and `embedding_f32` in
  [operators/](crates/tacosgpu-core/src/operators/). One new error, `InvalidFrequency`. No dependency, no
  `unsafe`, no allocation. A second Python oracle of seven files writes all of it again
  from the [positions page](docs/POSITIONS.md) and records the expected 32-bit words in
  [fixtures/positions/](fixtures/positions/README.md), 268 lines. CI runs it on both Linux runners.
  Scenarios P01 to P07 in [positions.feature](features/positions.feature); 46 mapped tests, 12 planned,
  58 in total.
- **The model's positions** — the pinned file declares YaRN by 4 from a trained context
  of 8192: the slow pairs turn four times slower at every position, the speed changes
  from pair 17 to pair 34, and queries and keys are multiplied by 1.1386294. The plan
  computes this once; a table of 128 values per position serves every head.
- **Exact quarter turns** — the size of an angle is multiplied by 128 digits of 2/π on
  whole numbers, so the largest float is reduced as exactly as 1. The eight 32-bit
  floats closest to a whole number of quarter turns are in the fixture.
- **Evidence** — "Core correctness" [51680740352](https://github.com/jeremienunez/tacosGPU/actions/runs/51680740352) and [51680842878](https://github.com/jeremienunez/tacosGPU/actions/runs/51680842878) on `4b04464`, six
  jobs each: P01 to P07 pass on x86-64, on native ARM64, as WASM32 under Node.js and with
  Rust 1.81, and the oracle writes the same 268 lines on both Linux runners. The first
  Rust run found every word with no change on either side. Details in the
  [validation record](icm/runs/s2-embedding-rope/03-validation.md).
- **Deliberate faults in the Rust code** — 103, one at a time: 93 make a scenario fail.
  The 10 others change no result: nine by a complete pass over the 2,139,095,039 positive
  32-bit floats, made once, and one by its own reason. The same pass named the values
  that one choice of the computation decides; eight are in the fixture.
- **Faults in the second writing** — 71, the fixture written again each time. The checks
  as first written let 8 through, each one word off and inside the stated distances:
  the oracle wrote another fixture without a word. Tests first (13 of 17 such values
  accepted), then the checks require the word: the nearest float for a logarithm, a
  sine, a cosine and the step between pairs, the three steps on fractions for the
  magnitude. Now 67 are stopped and 4 change no line.
- **Found on the way** — the three largest factors gave a plan whose magnitude was not a
  number, and are refused; three logarithms of the fixture are not the nearest float
  (within a billionth of a step of a tie), and are listed by name in the oracle; the
  distance of the angle is stated only where neither the slower speed nor the slower
  angle is a subnormal float; one case did not show what its comment said.
- **Decisions left to the owner** — YaRN as the file declares it; own logarithm, sine and
  cosine; definitions from the scalar code of the reference runtime; margins kept that
  change no result (last terms of the three sums, fourth word of 2/π); the order of
  additions of the logarithm; the nearest float required by the oracle on its values;
  `InvalidFrequency`, and `InvalidScale` for the three largest factors.
- **Limits** — no model file is read; nothing is compared with the reference runtime,
  whose logarithm, sine and cosine are the C library's (TG-006); no speed is measured;
  WASM32 runs under WASI, not in a browser; the distances are checked on the oracle's
  values, not proved for every input.
- **Next action** — the owner reviews pull request 16. After its merge, scope the third
  slice of TG-004 on `feature/tg-004-attention`: grouped-query attention.

## 2026-12-24 — TG-004 first slice merged

- **Merged** — [pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15), the correction of the owner's two reviews, into
  `feature/tg-004-row-operators` as `b0b496e`, on the owner's word; then
  [pull request 14](https://github.com/jeremienunez/tacosGPU/pull/14) into `main` as `f041b0b`, by the owner.
- **Between the two** — the validations of pull request 14 were run again on `b0b496e`:
  "Core correctness" [51659782524](https://github.com/jeremienunez/tacosGPU/actions/runs/51659782524) and [51659791342](https://github.com/jeremienunez/tacosGPU/actions/runs/51659791342), six jobs each, and one full
  local run of 19 commands. O01 to O07 pass on x86-64, on native ARM64, as WASM32 and
  with Rust 1.81; the oracle writes the same 137 lines on both Linux runners.
- **On `main`** — [run 51662075689](https://github.com/jeremienunez/tacosGPU/actions/runs/51662075689), six jobs passed. The tree is the tree that was
  validated.
- **Recorded here** — in the first commit of the next branch, as after each merge: no
  commit was made on the feature branch while it was under review.
- **Still the owner's** — the order of the operations in the normalization and the
  gated activation, kept as the reference runtime's scalar code has it.
- **Next** — scope the second slice of TG-004 on `feature/tg-004-embedding-rope`: the
  embedding lookup and the rotary positions.

## 2026-12-24 — TG-004 first slice: second review of the correction

- **Where** — [pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15), same branch `correction/tg-004-row-operators/pr-14`. Not
  merged: merging is the owner's decision.
- **Why** — the owner reviewed pull request 15 at `f5a86fe`: the Python oracle still
  accepted two wrong results when the fixture is written again. Both are results that
  the [operators page](docs/OPERATORS.md) fixes exactly and that the checks compared within a distance.
- **Corrected as written** (`59fde40`) — `check_exp` requires exactly 1 for the
  exponential of zero: the float just under 1, half a step away, was accepted.
  `check_swiglu` requires a zero for a gate at -88.73 or under: a result within 2^-120
  times the other value was accepted, -1e-7 for a gate of -1e30 and a value of 1e30.
- **Of the same kind** (`318f536`, a commit of its own) — every result that the page
  fixes exactly was listed and matched with a check. Two more were loose: past the ends
  of its range the exponential must be exactly zero or infinity, and a probability must
  be exactly zero for a score more than 104 under the largest.
- **Tests first** — `5daa974`, pushed alone: runs [51657165522](https://github.com/jeremienunez/tacosGPU/actions/runs/51657165522) and [51657175074](https://github.com/jeremienunez/tacosGPU/actions/runs/51657175074) failed on
  x86-64 and native ARM64 at the test of the oracle. One assertion of those tests was
  itself wrong (a distance of exactly 0 required of a right result) and is corrected in
  `318f536`; nothing else in them changed.
- **Evidence** — "Core correctness" [51657887884](https://github.com/jeremienunez/tacosGPU/actions/runs/51657887884) and [51657892859](https://github.com/jeremienunez/tacosGPU/actions/runs/51657892859) on `318f536`, six jobs
  each. Thirteen wrong values of thirteen are refused. From end to end, of four faults
  put in the second writing of the operators, the code of `f5a86fe` wrote three wrong
  fixtures; `318f536` writes none. The fixture, 137 lines, and the crate's source did
  not change. Details in the [validation record](icm/runs/s2-row-operators/03-validation.md), section "Second review".
- **Limits** — between -88 and -88.73 only the distance to zero is stated: the last gate
  whose exponential is finite is about -88.72283. In the sweeps the exact requirements
  apply to the one value in 16 that is compared.
- **Next** — the owner reviews pull request 15 again. Once it is merged into the feature
  branch, run the validations of pull request 14 again there.

## 2026-12-24 — TG-004 first slice: correction of pull request 14

- **Proposed** — [pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15), branch `correction/tg-004-row-operators/pr-14`, cut
  from `feature/tg-004-row-operators` at `127f3fd` and targeting it. Not merged: merging is
  the owner's decision.
- **Why** — the owner's review of [pull request 14](https://github.com/jeremienunez/tacosGPU/pull/14) asked for three corrections: two P2
  and one P3. Each was reproduced on the reviewed code before anything changed.
- **P2, digits lost in an intermediate value** — the normalization rounds `x * scale` to
  32 bits before the gain multiplies it, and the gated activation rounds
  `gate / (1 + exp(-gate))` before the other value does. Under the smallest normal float
  that rounding is to a multiple of 2^-149. With the smallest float, the largest gain and
  an epsilon of 4, the result is 0 where the exact one is 2.38418565e-7: 16,777,215
  steps, where the [operators page](docs/OPERATORS.md) stated 6. The page now states the steps where
  the intermediate value is at least 2^-125 in size, and under it the stated steps plus
  2^-150 times the size of the gain, or of the other value. The oracle checks exactly
  that on every value and no longer skips a subnormal result. Both cases are in the
  fixture, 137 lines, and O03 and O04 assert the zero and the distance.
- **The operators compute as before** — no word already recorded changes and
  `crates/tacosgpu-core/src` is untouched: `no_std`, no allocation. The order of the
  operations is the one of the scalar code of the reference runtime.
- **P2, wrong values accepted by the oracle's own checks** — the comparison with the
  committed fixture caught them, a regeneration would have recorded them. Now refused:
  a negative root; a NaN where a number is expected, in single values and on every
  swept value; a result that is not zero, or has the wrong sign, where the exact one is
  zero; a missing result; a probability outside 0 to 1, or a row that does not add up
  to 1 within 2^-22; a tie not rounded to the even float. 16 wrong values of 16 are
  refused, where 15 were accepted and one ended in a Python error. From end to end, of
  seven faults put in the second writing of the operators, the reviewed code wrote four
  wrong fixtures and the corrected code none.
- **P3, O07** — two rows, the first valid, a NaN or an infinity in the second:
  `NonFiniteInput`, and the first row keeps its words. The operator already did it; the
  test did not ask. A deliberate fault that the earlier tests let through now fails.
  The same gap existed for the other row of the gated activation: one case more.
- **Tests first** — `6ba2a6f` holds the tests and the two cases, pushed alone:
  [run 51652351655](https://github.com/jeremienunez/tacosGPU/actions/runs/51652351655) failed on x86-64, on native ARM64, as WASM32 and with Rust 1.81.
  The tests are unchanged since.
- **Evidence** — "Core correctness" [51653956752](https://github.com/jeremienunez/tacosGPU/actions/runs/51653956752) and [51654041178](https://github.com/jeremienunez/tacosGPU/actions/runs/51654041178) on `f0b811b`, six jobs
  each. The oracle writes the same 137 lines on both Linux runners, with the largest
  distances of the first delivery. Details in the
  [validation record](icm/runs/s2-row-operators/03-validation.md), section "Review fixes".
- **Beyond the review** — the checks of the normalization, of the gated activation and of
  the addition also count their results; the sign of a sum that is exactly zero is
  checked; the exponential's check refuses a negative result. The helpers on fractions
  moved to a new file, `operator_fractions.py`, to keep every code file within 200 lines.
- **Decision left to the owner** — the loss is stated and checked, not removed. Removing
  it means another order of operations than the reference runtime's scalar code, and
  other words than that code gives.
- **Limits** — the new bound is checked on five values of the oracle, not proved. The
  deliberate faults are one-time local runs. Nothing here reads a model file or measures
  a speed.
- **Next** — the owner reviews pull request 15. Once it is merged into the feature
  branch, run the validations of pull request 14 again there.

## 2026-12-24 — TG-004 first slice: the operators that act on one row of values

- **Proposed** — [pull request 14](https://github.com/jeremienunez/tacosGPU/pull/14), branch `feature/tg-004-row-operators`, cut from
  `main` at `6eb91b7`. Not merged: merging is the owner's decision.
- **Delta** — the core gains six functions, exported from `lib.rs`: `sqrt_f32` and `exp_f32`
  in [elementary/](crates/tacosgpu-core/src/elementary/), and `rms_norm_f32`, `swiglu_f32`, `softmax_f32` and
  `add_f32` in [operators/](crates/tacosgpu-core/src/operators/), one file each. They work in 32-bit floats,
  in place, without allocation, and refuse non-finite values; one new error,
  `InvalidEpsilon`. A Python oracle of five files writes the operators a second time from
  the [operators page](docs/OPERATORS.md) and records the expected 32-bit words in
  [fixtures/operators/](fixtures/operators/README.md). CI runs it on both Linux runners. Scenarios O01 to
  O07 in [operators.feature](features/operators.feature); 39 mapped tests, 12 planned, 51 in total.
- **Why own functions** — Rust has no `f32::sqrt` and no `f32::exp` without the standard
  library, on 1.81 and on 1.95, and the core takes no dependency. Both functions use only
  operations that IEEE 754 defines to the last bit: the same input words give the same
  output words on every machine, which the reference runtime does not offer.
- **Evidence** — "Core correctness" [51648216615](https://github.com/jeremienunez/tacosGPU/actions/runs/51648216615) and [51648290234](https://github.com/jeremienunez/tacosGPU/actions/runs/51648290234) on `d8043f6`, six
  jobs each: O01 to O07 pass on x86-64, on native ARM64, as WASM32 under Node.js and with
  Rust 1.81, and the oracle writes the same 135 lines on both Linux runners. The oracle
  compares each word with exact arithmetic before writing it. The first Rust run found
  every word with no change on either side. Details in the
  [validation record](icm/runs/s2-row-operators/03-validation.md).
- **Deliberate faults** — 57, one at a time: 54 make a scenario fail. The first round, on a
  fixture of 123 lines, missed two real differences, and a second round a third: `k` cut
  instead of rounded in the exponential (7 floats of 2,240,020,482 show it), squares kept
  in 64 bits, and epsilon added to a mean still in 64 bits. Twelve expected results were
  added and the tests now compute each of these other ways and require other words. The
  3 faults left change no result on any 32-bit float, by complete passes made once.
- **Found in review** — a mean square plus epsilon over the 32-bit range gave a row of
  zeros without an error; it is `NonFiniteOutput` now.
- **Decisions left to the owner** — own square root and exponential rather than a
  dependency; definitions taken from the scalar code of the reference runtime, without its
  vector approximations of the exponential; the exponential keeps a last term and two
  constants for ln 2 that change no result; distances to exact arithmetic stated in steps
  and checked on the oracle's values, not proved; the new error `InvalidEpsilon`; TG-004
  in three slices.
- **Limits** — no model file is read; nothing is compared with the reference runtime on
  real activations (TG-006); no speed is measured; WASM32 runs under WASI, not in a
  browser.
- **Next action** — after the merge, scope the second slice of TG-004 on a new
  `feature/tg-004-` branch: the embedding lookup and the rotary positions, with a sine and
  a cosine that give the same words on every machine.

## 2026-12-24 — Second slice of TG-003 merged

- **Merged** — by the owner: [pull request 13](https://github.com/jeremienunez/tacosGPU/pull/13) into `main` as `6eb91b7`. Its tree is
  the one of `fafb564`. TG-003 has no open box left.
- **Runs** — on `fafb564`: "Core correctness" [51637989997](https://github.com/jeremienunez/tacosGPU/actions/runs/51637989997) and [51637996997](https://github.com/jeremienunez/tacosGPU/actions/runs/51637996997).
  On `main`: [51638560853](https://github.com/jeremienunez/tacosGPU/actions/runs/51638560853). All green, six jobs each. "Real model import" did not
  start, on the branch or on `main`: no file of its list changed.
- **No automatic review** — the reviewer of the repository answered again that the review
  quota of the account was used up. The owner's review is the only one.
- **Records** — [TODO](TODO.md) and the [validation](icm/runs/s0-edge-study-layout/03-validation.md) and
  [delivery](icm/runs/s0-edge-study-layout/04-delivery.md) records of the run said "proposed". They now name
  the merge commit and the runs. Nothing else changes in this entry.
- **Next action** — scope the first slice of TG-004 on `feature/tg-004-row-operators`: the
  operators that act on one row of values, with fixtures from an independent oracle.

## 2026-12-24 — TG-003 second slice: the two programs of the edge study under 200 lines

- **Proposed** — [pull request 13](https://github.com/jeremienunez/tacosGPU/pull/13), branch `feature/tg-003-edge-study-layout`, cut from
  `main` at `6207280`. Not merged: merging is the owner's decision.
- **Delta** — `research/edge/lab.rs`, 239 lines, keeps its name and becomes the entry, 72
  lines, of the folder [lab/](research/edge/lab/) of three files. `research/edge/model_probe.py`, 267
  lines, keeps its name and holds 184; seven functions and the model's dimensions move to
  [model_probe_math.py](research/edge/model_probe_math.py). Code is moved, not rewritten: four Rust functions
  gained `pub(super)`, no line of Python changes. [check_layout.py](scripts/check_layout.py) holds no
  file at a length of its own any more, and its test says so. Each workflow of the study
  also starts on a change of the new files. `run.sh`, `probe.sh`, the data, the report and
  the paper are untouched.
- **Evidence** — both splits are regenerated from the old files; the syntax tree of each of
  the 13 Python functions is unchanged. Before and after on the same machine: 48
  fingerprints of the Rust output values, the error fields of the 96 lines of the benchmark,
  the 12 lines of results of the probe on the pinned file and its 4,975,376 bytes of
  captured vectors are identical. Those 12 lines are the published `probe128.json`, digit
  for digit. The study's workflows, started by hand on the branch and on `main` at the
  same minute: "Edge Q1 laboratory" [51636603272](https://github.com/jeremienunez/tacosGPU/actions/runs/51636603272) against [51636594728](https://github.com/jeremienunez/tacosGPU/actions/runs/51636594728), same
  error fields on ARM64, x86-64 and Chrome; "Edge model sensitivity" [51636607326](https://github.com/jeremienunez/tacosGPU/actions/runs/51636607326) against
  [51636599089](https://github.com/jeremienunez/tacosGPU/actions/runs/51636599089), same lines for both datasets. [Validation record](icm/runs/s0-edge-study-layout/03-validation.md).
- **Speed** — the old and the new benchmark programs, run in turn on one quiet core of the
  VM, differ by less than one program differs from itself between two runs. That shows no
  change and proves none. The published timings are not measured again.
- **Found on the way** — with today's documents the probe gives the published `refine.json`
  in every digit and not the published `holdout.json`. The inputs of the second already
  differed on `main` before pull request 12: its source documents changed since the
  measurement, as the README of the study warns.
- **Decisions left to the owner** — `lab.rs` declares its files with `path` attributes, since
  it is compiled alone and as a module of `replay.rs`; the new Python file is named
  `model_probe_math.py`; the Rust files of the study stay unformatted and outside `lint`.
- **Next action** — after the owner's review and merge: scope the first slice of TG-004,
  the first operators of the reference path with deterministic fixtures.

## 2026-12-24 — First slice of TG-003 merged

- **Merged** — by the owner: [pull request 12](https://github.com/jeremienunez/tacosGPU/pull/12) into `main` as `6207280`. Its tree is
  the one of `0903604`.
- **Runs** — on `0903604`: "Core correctness" [51631984666](https://github.com/jeremienunez/tacosGPU/actions/runs/51631984666) and [51631991214](https://github.com/jeremienunez/tacosGPU/actions/runs/51631991214),
  "Real model import" [51631991095](https://github.com/jeremienunez/tacosGPU/actions/runs/51631991095). On `main`: [51634521710](https://github.com/jeremienunez/tacosGPU/actions/runs/51634521710) and [51634521768](https://github.com/jeremienunez/tacosGPU/actions/runs/51634521768).
  All green, the jobs `lint` and `minimum-rust` included.
- **No automatic review** — the reviewer of the repository answered that the review quota
  of the account was used up. The owner's review is the only one.
- **Records** — [TODO](TODO.md) and the [validation](icm/runs/s0-toolchain-hygiene/03-validation.md) and
  [delivery](icm/runs/s0-toolchain-hygiene/04-delivery.md) records of the run said "proposed". They now name
  the merge commit and the runs. Nothing else changes in this entry.
- **Next action** — scope the second slice of TG-003 on `feature/tg-003-edge-study-layout`:
  `research/edge/lab.rs` and `research/edge/model_probe.py` under 200 lines, by moving
  code only, with the evidence of their own workflows.

## 2026-12-24 — TG-003 first slice: format, lint and minimum version in CI

- **Proposed** — [pull request 12](https://github.com/jeremienunez/tacosGPU/pull/12), branch `feature/tg-003-toolchain-hygiene`, cut from
  `main` at `51a2846`. Not merged: merging is the owner's decision.
- **Delta** — two jobs in "Core correctness": `lint` (format check, then Clippy with
  warnings as errors) and `minimum-rust` (workspace tests with the version that the
  manifest declares). `matrix.rs`, 258 lines, is the folder [matrix/](crates/tacosgpu-core/src/matrix/)
  of six files. `rustfmt` is applied to the files that predate [rustfmt.toml](rustfmt.toml).
  Three commits, one per kind of change. No behaviour changes; no dependency is added.
- **Evidence** — the commit that only adds the jobs was pushed alone: [its run](https://github.com/jeremienunez/tacosGPU/actions/runs/51629748381)
  failed on formatting and named the five files. On `3fd0e9b`: "Core correctness"
  [51631058231](https://github.com/jeremienunez/tacosGPU/actions/runs/51631058231) and [51631134146](https://github.com/jeremienunez/tacosGPU/actions/runs/51631134146), six jobs green on x86-64,
  native ARM64 and WASM32, and "Real model import" [51631134046](https://github.com/jeremienunez/tacosGPU/actions/runs/51631134046). The lint and
  the minimum-version checks were seen failing on a deliberate fault in a copy of the tree.
  The split was regenerated from the old file and the format commit from its parent: both
  give the committed files. [Validation record](icm/runs/s0-toolchain-hygiene/03-validation.md).
- **Not only spacing** — in `scalar_products.rs` the formatter removed the braces of a
  closure made of one expression. The generated documentation of `PackedMatrix` shows
  three `impl` blocks where it showed one, with the same methods.
- **Limits** — no timing is compared. `lint` covers the two crates of the workspace: the
  Rust files of the edge study are outside it and differ from `rustfmt`.
- **Decisions left to the owner** — `lint` follows the toolchain of the runner, so a new
  Rust release can turn it red on an unrelated change; the other choice is a pinned
  version raised by hand. `minimum-rust` tests on x86-64 only.
- **Next action** — after the owner's review and merge: the second slice of TG-003,
  `research/edge/lab.rs` and `research/edge/model_probe.py` under 200 lines, with the
  evidence of their own workflows.

## 2026-12-24 — Third slice of TG-002 merged

- **Merged** — by the owner: [pull request 11](https://github.com/jeremienunez/tacosGPU/pull/11) into the feature branch as `b097254`,
  then [pull request 10](https://github.com/jeremienunez/tacosGPU/pull/10) into `main` as `51a2846`.
- **Validations run again in between** — on `b097254`, whose tree is the one of `7f7cfa5`
  that pull request 11 validated: "Core correctness" [51628658627](https://github.com/jeremienunez/tacosGPU/actions/runs/51628658627) (push [51628649898](https://github.com/jeremienunez/tacosGPU/actions/runs/51628649898))
  and "Real model import" [51628658699](https://github.com/jeremienunez/tacosGPU/actions/runs/51628658699), green on x86-64 and native ARM64, with M04
  to M07 also as WASM32. On the owner's VM the repository checks, the seven script tests,
  the workspace tests with Rust 1.95.0 and 1.81.0, Clippy and M08 on the pinned file
  passed on the same commit. On `main`: [51629066498](https://github.com/jeremienunez/tacosGPU/actions/runs/51629066498) and [51629066510](https://github.com/jeremienunez/tacosGPU/actions/runs/51629066510).
- **Records** — [TODO](TODO.md) and the [validation](icm/runs/s0-memory-accounting/03-validation.md) and
  [delivery](icm/runs/s0-memory-accounting/04-delivery.md) records of the run still said "proposed". They now name
  the merge commits and the runs. Nothing else changes in this entry.
- **Still open for the owner** — whether the KV cache counts in the 25 % of NFR-03
  ([arithmetic](docs/MEMORY.md)).
- **Next action** — scope the first slice of TG-003 on `feature/tg-003-toolchain-hygiene`:
  formatting and Clippy checked in CI, and the kernel file under 200 lines.

## 2026-12-24 — TG-002 memory accounting review

[PR 11](https://github.com/jeremienunez/tacosGPU/pull/11) corrects [PR 10](https://github.com/jeremienunez/tacosGPU/pull/10)
at `8aaa569`. The [regression tests](https://github.com/jeremienunez/tacosGPU/commit/30f7fadac3f1600f5eb003187157b237b0e288db) failed
[before the fixes](https://github.com/jeremienunez/tacosGPU/actions/runs/51613350813).

- `170d63c` corrects `9f67c09`. A K/V projection after a gap now invalidates
  the plan. The Rust check uses constant extra space.
- `1919f67` corrects `97b3400`. Python checks the same indices, rejects
  invalid tokenizer lengths and requires exactly one of `--check` and `--write`.
- `d649376` corrects `8fcc27e`. M08 reads 5,945,120 bytes, a reduction of
  1,394,912 bytes. Both the file position and the buffer end at the first tensor.
- [Core checks](https://github.com/jeremienunez/tacosGPU/actions/runs/51614105236) and
  [real model](https://github.com/jeremienunez/tacosGPU/actions/runs/51614105195) passed on `d649376`.
  The 11 reference lines are unchanged. See the [validation record](icm/runs/s0-memory-accounting/03-validation.md#correction-for-pr-10).
- Before merging into `main`, verify both workflows on the combined head of PR 10.

## 2026-12-24 — Memory accounting of the pinned model

- **Why** — next action of the previous entry. The [PO](docs/PO.md) wants a memory plan
  built from the header of the model file, before anything is loaded. The ledger
  existed; its figures were typed by hand.
- **Added** — the crate counts the bytes that a model file fixes, from its directory
  alone: weights, scales, stored tokenizer, one row of logits, and the KV cache for a
  chosen context in 32-bit or 16-bit values. `memory.rs` becomes the folder
  [memory/](crates/tacosgpu-core/src/memory/) of nine short files; the ledger moved
  unchanged. A directory whose keys and tensors disagree gives a typed refusal and no
  figure. Scratch, staging and margin are not in the file: `WorkingBytes` has no
  default, the caller must state them.
- **Independent check** — [model_memory.py](scripts/model_memory.py) computes the same
  figures from the reference manifest, with no Rust code, and records
  [11 lines](fixtures/bonsai-1.7b/memory_plan.tsv). Scenarios M04 to M08; M08 reads
  7 MB of the 248 MB file and must find these lines.
- **Figures of the pinned model** — weights 215,483,648; scales 26,873,504; tokenizer
  5,925,480; logits 606,676; KV cache at context 512: 117,440,512 in 32-bit values,
  58,720,256 in 16-bit. [Memory page](docs/MEMORY.md). llama.cpp prints the same
  sizes for the tensors, the cache and the logits; that comparison was made by hand.
- **Evidence** — on `76ab6c7`: "Core correctness" [51610029589](https://github.com/jeremienunez/tacosGPU/actions/runs/51610029589) (push [51609940726](https://github.com/jeremienunez/tacosGPU/actions/runs/51609940726))
  with M04 to M07 on x86-64, native ARM64 and WASM32; "Real model import" [51610029483](https://github.com/jeremienunez/tacosGPU/actions/runs/51610029483)
  with M08 on both runners. Locally with Rust 1.95.0 and 1.81.0. 27 deliberate faults
  in the memory code are caught by the tests, after one survivor led to a new case.
  [Validation record](icm/runs/s0-memory-accounting/03-validation.md).
- **Finding** — NFR-03 aims at a working overhead of at most 25 % of the weights at
  context 512. The KV cache alone is 48.5 % of the tensor bytes in 32-bit values and
  24.2 % in 16-bit values. Arithmetic, not a measure. The PO is unchanged.
- **Left to the owner** — whether the KV cache counts in NFR-03; the choices of the
  [scope gate](icm/runs/s0-memory-accounting/01-scope.check.md): absent keys refused, tokenizer as stored
  bytes, exact context, device metadata in a later slice.
- **Limits** — no memory was measured; only a dense Qwen3 directory is accepted; no
  tokenizer, inference or device.
- **Proposed** — [pull request 10](https://github.com/jeremienunez/tacosGPU/pull/10), not merged.
- **Next action** — after the owner's review and merge: TG-003, `cargo fmt --check`
  and Clippy in CI, and the three older files under 200 lines.

## 2026-12-24 — Second slice of TG-002 merged

- **Merged** — by the owner: [pull request 9](https://github.com/jeremienunez/tacosGPU/pull/9) into the feature branch as `032a7b8`,
  then [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7) into `main` as `e032301`. [Pull request 8](https://github.com/jeremienunez/tacosGPU/pull/8) had been merged
  into the feature as `87111bf` at the owner's request.
- **Validations run again in between** — the three workflows, green on x86-64 and
  native ARM64, on `87111bf` and again on `032a7b8` ([51604045130](https://github.com/jeremienunez/tacosGPU/actions/runs/51604045130),
  [51604045156](https://github.com/jeremienunez/tacosGPU/actions/runs/51604045156), [51604044999](https://github.com/jeremienunez/tacosGPU/actions/runs/51604044999)). On `87111bf` also the local checks and the real
  model on the owner's VM: 186 lines identical. On `main`: [51605669397](https://github.com/jeremienunez/tacosGPU/actions/runs/51605669397),
  [51605669483](https://github.com/jeremienunez/tacosGPU/actions/runs/51605669483) and [51605669358](https://github.com/jeremienunez/tacosGPU/actions/runs/51605669358).
- **Records** — [TODO](TODO.md) and the [validation](icm/runs/s0-reference-run/03-validation.md) and
  [delivery](icm/runs/s0-reference-run/04-delivery.md) records of the run still said "proposed" and left one
  box open. They now name the merge commits and the runs. Nothing else changes in this entry.
- **Next action** — scope the memory accounting of the pinned model on
  `feature/tg-002-memory-accounting`.

## 2026-12-24 — Second correction of the reference run

- [PR #8](https://github.com/jeremienunez/tacosGPU/pull/8) merged into the branch of [PR #7](https://github.com/jeremienunez/tacosGPU/pull/7) at [`87111bf`](https://github.com/jeremienunez/tacosGPU/commit/87111bf13329b6b6ec7032705cbbee9bb51adc4d).
- [PR #9](https://github.com/jeremienunez/tacosGPU/pull/9) reproduced two remaining defects in [`f47bb57`](https://github.com/jeremienunez/tacosGPU/commit/f47bb5792e153b54033f75b514218e62e88cc47c).
  Both fetchers accepted a hidden edit when grep failed. A 64 MiB stale
  prompt exhausted a process limited to 48 MiB.
- [`7cffd9b`](https://github.com/jeremienunez/tacosGPU/commit/7cffd9bcf0f80702ade311f901d6aaa5605f1a7b) rejects failed index checks. [`789880d`](https://github.com/jeremienunez/tacosGPU/commit/789880d8832d4b7077403f10ff99834352e920df) reads up to the expected UTF-8
  length plus one byte to detect trailing data. All six local script suites
  and eight PR jobs passed on `789880d`. See the [validation record](icm/runs/s0-reference-run/03-validation.md#second-correction).
- **Next** — check the [PR #7 workflows](https://github.com/jeremienunez/tacosGPU/pull/7/checks) on the commit containing both corrections.

## 2026-12-24 — Correction of pull request 7: three ways to record or accept something wrong

- **Why** — the owner's review of [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7) at `75c7984`: changes requested, one
  P1 and two P2, each reproduced by him.
- **Fixed, P1** — a row of logits with a NaN or an infinity could be written into a
  reference and then reproduced by `--check --exact`. [reference_outputs.py](scripts/reference_outputs.py) now
  requires every row to be finite before its summary is computed. Fix `95cc2b9`.
- **Fixed, P2** — a source file edited or deleted behind Git's `assume-unchanged` or
  `skip-worktree` mark was accepted as the pinned source. [fetch_reference_runtime.sh](scripts/fetch_reference_runtime.sh)
  now refuses any file that carries such a mark. Fix `07871fc`. The twin script
  [fetch_reference_reader.sh](scripts/fetch_reference_reader.sh), merged earlier, had the same defect: fix `1b803e3`,
  in its own commit.
- **Fixed, P2** — with the text of a prompt changed under the same name,
  [reference_upstream.py](scripts/reference_upstream.py) validated the kept run of the old text. The kept text must
  now equal the prompt, for every prompt, before any upstream program runs. Fix `f4b939b`.
- **Remarks applied** — the comment of [reference_run.cpp](reference/reference_run.cpp) no longer claims that
  every step is in 32-bit floats (`2755e55`). The tolerances 0.5 and 0.06 are written as
  serving the comparison of the reference runtime between architectures only; the
  thresholds of the engine are to be defined apart in TG-006, against an independent
  scalar F32 oracle ([TODO](TODO.md), [reference page](docs/REFERENCE.md)).
- **Tests first** — `a40b123` holds only tests; the four test files fail at that commit.
  Before the fixes, 7 of 9 non-finite rows were recorded, the hidden changes were
  accepted on the real sources, and the stale prompt passed on the real kept run. This
  evidence is local: no CI run exists on the tests alone.
- **Evidence after** — on `2755e55`: [51560597383](https://github.com/jeremienunez/tacosGPU/actions/runs/51560597383), [51560597394](https://github.com/jeremienunez/tacosGPU/actions/runs/51560597394) and [51560597442](https://github.com/jeremienunez/tacosGPU/actions/runs/51560597442), green on
  x86-64 and native ARM64. The recorded outputs are unchanged and reproduced as before.
  Eleven weakened versions of the fixes each make a test fail.
  [Validation record](icm/runs/s0-reference-run/03-validation.md), section "Review fixes".
- **Limit** — the fetch scripts rely on Git to compare files: a checkout whose own Git
  settings were altered is outside what they verify.
- **Proposed** — [correction pull request 8](https://github.com/jeremienunez/tacosGPU/pull/8) into `feature/tg-002-reference-run`, not merged.
- **Next action** — the owner's decision on pull request 8. Once it is merged into the
  feature: run the validations of pull request 7 again, then the merge into `main`.

## 2026-12-24 — Reference run: tokens and logits of the pinned model

- **Added** — llama.cpp at the pinned revision is built from its source and run on the
  pinned model. [fetch_reference_runtime.sh](scripts/fetch_reference_runtime.sh) fetches and verifies the source;
  [reference/](reference/) holds the build file and a C++ program of 179 lines that calls the
  public interface only; [reference_outputs.py](scripts/reference_outputs.py) runs it on [20 prompts](fixtures/bonsai-1.7b/prompts.json) and
  writes or compares [reference_outputs.tsv](fixtures/bonsai-1.7b/reference_outputs.tsv): token ids, 8 continuations and the
  summaries of 148 rows of logits. [reference_upstream.py](scripts/reference_upstream.py) checks the program against
  two programs of llama.cpp. Workflow [Reference runtime](.github/workflows/reference.yml). Page: [docs/REFERENCE.md](docs/REFERENCE.md).
- **Evidence** — run [51483346636](https://github.com/jeremienunez/tacosGPU/actions/runs/51483346636) on `294ee93`: the x86-64 runner reproduces the
  recorded file line for line; the native ARM64 runner gives the same token ids, logits
  0.134 away at most; both agree with `llama-tokenize` and, bit for bit, with `llama-debug`.
  [Validation record](icm/runs/s0-reference-run/03-validation.md).
- **Finding** — the pinned runtime rounds activations to 8-bit integers before each
  product with a Q1_0 tensor, and its x86 and ARM code for that step differ. On one
  architecture the logits were identical on every machine tried (four x86-64 processors,
  two compilers; two ARM64 processors). Between x86-64 and ARM64 they differ by up to
  0.15, with the same token ids and the same first token everywhere. The reference is
  therefore not an exact 32-bit computation: the engine will be near it, not equal.
- **Changed during the work** — the first tolerance, 0.01 with a lead of 0.1, was a guess
  made before run [51478959782](https://github.com/jeremienunez/tacosGPU/actions/runs/51478959782) showed that difference. It is now 0.5 on a logit, 0.06
  on the mean and deviation of a row, and a recorded choice must lead by 1.0; the
  continuations stop before their first close choice. By default the runtime also keeps
  attention keys and values as 16-bit floats, 0.21 away: the program asks for 32 bits.
- **Decisions left to the owner** — a C++ program in the repository; the 32-bit path as
  the reference; summaries and a SHA-256 instead of full rows; no build cache in CI; the
  three figures above. Listed in the [delivery record](icm/runs/s0-reference-run/04-delivery.md).
- **Limits** — 8 evaluated prompts, 34 tokens of context at most, greedy only, short
  continuations. No Rust code reads the file; no scenario is closed; `crates/` is
  unchanged. Distance to an exact 32-bit product not measured: noted under TG-006.
- **Proposed** — [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7), not merged.
- **Next action** — after the owner's review and merge: memory accounting of the pinned
  model from its directory, on `feature/tg-002-memory-accounting`.

## 2026-12-24 — First slice of TG-002 merged

- **Merged** — at the owner's request: [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6) into the
  feature branch as `5066c04`, then [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5) into `main` as `eb73e04`.
- **Validations run again in between** — on `5066c04`: "Core correctness"
  [51472656516](https://github.com/jeremienunez/tacosGPU/actions/runs/51472656516) and "Real model import" [51472656537](https://github.com/jeremienunez/tacosGPU/actions/runs/51472656537), green on x86-64 and
  native ARM64. On `main`: [51472958985](https://github.com/jeremienunez/tacosGPU/actions/runs/51472958985) and [51472959046](https://github.com/jeremienunez/tacosGPU/actions/runs/51472959046).
- **Records** — [TODO](TODO.md) and the [validation](icm/runs/s0-pinned-model/03-validation.md) and
  [delivery](icm/runs/s0-pinned-model/04-delivery.md) records of the run still said "not merged". They now name the
  merge commits and the runs. Nothing else changes in this entry.
- **Next action** — scope the run of the reference runtime on
  `feature/tg-002-reference-run`.

## 2026-12-24 — A directory in the place of a pinned file is refused

- **Why** — the owner's second remark on the download fix of [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6):
  with a directory, or a link to one, where a pinned file is expected, the
  script downloaded, moved the temporary file inside that directory and
  reported `OK`.
- **Fixed** — [fetch_pinned_model.sh](scripts/fetch_pinned_model.sh) checks
  every destination before the first download and refuses such a directory
  with exit code 2, leaving it as it was. The final rename is `mv -fT --`
  (`24ac718`, corrects `093eaba`).
- **Tests first** — five cases added to [test_fetch_pinned_model.py](scripts/tests/test_fetch_pinned_model.py)
  in `daaa0e4`: a directory and a link, for the first and the last pinned
  file, and a directory that appears during the download. They failed before
  the fix, in CI too: runs [51469193717](https://github.com/jeremienunez/tacosGPU/actions/runs/51469193717) and [51469184906](https://github.com/jeremienunez/tacosGPU/actions/runs/51469184906).
- **Evidence** — at `7b34c42`: "Core correctness" [51469380794](https://github.com/jeremienunez/tacosGPU/actions/runs/51469380794) and
  "Real model import" [51469380856](https://github.com/jeremienunez/tacosGPU/actions/runs/51469380856) passed on x86-64 and native ARM64.
  Details: [validation record](icm/runs/s0-pinned-model/03-validation.md).
- **Unchanged** — the Rust code, the pins and the reference manifest. The
  peak memory of the reference script stays near 800 MiB, as recorded below.
- **Next action** — the owner merges pull request 6 into the feature; then
  run the validations of pull request 5 again on the feature branch.

## 2026-12-23 — Safe downloads and a verified reference reader (correction of pull request 5)

- **Why** — the owner's [review of pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5#issuecomment-8013363525) at `a580162`: a
  failed download replaced the file already there with partial bytes, and a
  cached reference reader was reused without looking at its files.
- **Fixed** — [fetch_pinned_model.sh](scripts/fetch_pinned_model.sh) downloads
  to a temporary file beside the target, verifies size and SHA-256, then
  renames it in one step; the temporary file is removed on failure or
  interruption (`093eaba`, corrects `4a36762`).
  [fetch_reference_reader.sh](scripts/fetch_reference_reader.sh) reuses a
  directory only at the pinned revision with `gguf-py` unmodified, stops on a
  Git error and never changes what it finds (`3ce11d6`, corrects `4a36762`).
- **Changed** — [model_reference.py](scripts/model_reference.py) hashes the
  file in pieces and reads tensors as views (`7e62d76`), and needs Python
  3.11 like the pinned NumPy (`c09beac`). The manifest is unchanged.
- **Tests first** — [test_fetch_pinned_model.py](scripts/tests/test_fetch_pinned_model.py)
  and [test_fetch_reference_reader.py](scripts/tests/test_fetch_reference_reader.py)
  (`2042d98`), run by CI on both Linux runners (`0c72ba9`). They failed before
  the fixes: [run 51466800636](https://github.com/jeremienunez/tacosGPU/actions/runs/51466800636).
- **Applied** — first correction of [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5): branch
  `correction/tg-002-pinned-model/pr-5`, cut from the feature at `a580162`,
  proposed as [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6).
- **Evidence** — at `573ef40`: "Core correctness" [51467807753](https://github.com/jeremienunez/tacosGPU/actions/runs/51467807753) and
  "Real model import" [51467807791](https://github.com/jeremienunez/tacosGPU/actions/runs/51467807791) passed on x86-64 and native ARM64.
  The workflow now also checks that a second fetch reuses the verified files
  without download. Details: [validation record](icm/runs/s0-pinned-model/03-validation.md).
- **Limitations** — a process killed outright can leave a hidden `.partial`
  file; the target is never partial. The peak memory of the reference script
  stays near 800 MiB: the hashing copy is gone, the rest is `gguf-py`'s index
  of the vocabulary and the mapped tensor pages.
- **Next action** — the owner merges pull request 6 into the feature; then
  run the validations of pull request 5 again on the feature branch.

## 2026-12-23 — G01 passed on the real model, x86-64 and ARM64

- **Published** — branch `feature/tg-002-pinned-model` is [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5)
  into `main`. Not merged: that is the owner's decision.
- **Evidence** — workflow "Real model import", runs [51462764724](https://github.com/jeremienunez/tacosGPU/actions/runs/51462764724) at
  `13b67c0` and [51463093674](https://github.com/jeremienunez/tacosGPU/actions/runs/51463093674) at `c5e5e0e`, on Linux x86-64 and native
  ARM64: pinned files verified by size and SHA-256, committed manifest
  reproduced by `gguf-py` (348 lines identical), G01 failing without the file
  and passing on it. "Core correctness" passed on the same commits. Details
  and quoted log lines: [validation record](icm/runs/s0-pinned-model/03-validation.md).
- **History kept** — the validation gate first read `fail:` while nothing had
  run on ARM64 or in CI; that attempt stays in the [gate record](icm/runs/s0-pinned-model/03-validation.check.md).
- **Changed** — `c5e5e0e` moves the workflow to `actions/setup-python@v7`
  after a Node.js deprecation warning in the first run.
- **Status** — G01 is marked passed in the [BDD matrix](docs/BDD.md): 27
  scenarios with a passing test, 12 planned. G01 covers the directory,
  checksums, scales and first rows; no tokenizer, inference or device.
- **Limitations** — G01 does not run as WASM32; the memory bound is checked on
  Linux only; no reference runtime has run.
- **Next action** — after review and merge of pull request 5: build llama.cpp
  at the pinned revision, run it on the pinned files with fixed prompts and
  record golden tokens and logits (TG-002), on a new branch cut from `main`.

## 2026-12-23 — TG-002 first slice: pinned real model and G01

- **Context** — [pull request 1](https://github.com/jeremienunez/tacosGPU/pull/1) is merged into `main` as `b95dacd`
  ([CI on main](https://github.com/jeremienunez/tacosGPU/actions/runs/51456720767)). TG-002 starts on branch
  `feature/tg-002-pinned-model`, run [s0-pinned-model](icm/runs/s0-pinned-model/01-scope.md).
- **Added** — the [model page](docs/MODEL.md) pins Bonsai 1.7B Q1_0, its
  tokenizer and its chat template by revision, size and SHA-256, and the
  reference reader (`gguf-py` of llama.cpp) by revision.
  [fetch_pinned_model.sh](scripts/fetch_pinned_model.sh) enforces the pins.
  [model_reference.py](scripts/model_reference.py) writes the
  [reference manifest](fixtures/bonsai-1.7b/README.md) with that reader and
  NumPy, and no code of this repository.
- **Added** — scenario G01 moves from the roadmap to [model.feature](features/model.feature)
  with test `bdd_g01` in [tests/model.rs](crates/tacosgpu-core/tests/model.rs):
  the whole file through `Gguf::parse`, 32 pairs and 310 tensors compared with
  the manifest, scales and first decoded row of the 197 Q1_0 tensors, payloads
  proven to be views into the file, altered manifests refused by name.
- **Added** — workflow [Real model import](.github/workflows/model.yml) on
  x86-64 and native ARM64. It runs only when the reader, the test, the
  manifest or the scripts change.
- **No change of behavior** — no file of the library or of the benchmark differs from `main`.
- **Decisions open to the owner** — the reference is a reader, not a runtime
  build; "tokenizer with a known hash" is the SHA-256 of the official file
  plus equality of the vocabulary, merges and template stored in the GGUF;
  the G01 test is ignored by default and fails when asked to run without the
  file. The project licence stays the owner's choice.
- **Evidence** — local, Linux x86-64 only: [validation record](icm/runs/s0-pinned-model/03-validation.md).
  The registry counts 27 mapped tests and 12 future scenarios.
- **Not verified** — ARM64, WASM beyond compilation of the ignored test, and
  the new workflow: none has run for this branch, which is not published.
  G01 stays unticked in [TODO](TODO.md) and the validation gate stays failed until they have.
- **Next action** — publish `feature/tg-002-pinned-model`, open its pull
  request into `main`, read the two runs of "Real model import" and the usual
  CI, then record them in the validation record and close G01 or correct.

## 2026-12-23 — Check accented paths against the 200-line limit

[PR #4](https://github.com/jeremienunez/tacosGPU/pull/4) corrects `aa54dee` from [PR #3](https://github.com/jeremienunez/tacosGPU/pull/3).
The [regression test](scripts/tests/test_layout.py) failed on `ed1f6e1` and passed locally
with NUL-separated Git paths. Recheck [PR #1](https://github.com/jeremienunez/tacosGPU/pull/1) after merging the correction.

## 2026-12-23 — GGUF reader split under the 200-line rule

- **Changed** — the owner asked for at most 200 lines per code file, very long
  test files excepted, and for names a reader who does not program can follow
  (rule text in [pull request 2](https://github.com/jeremienunez/tacosGPU/pull/2)). The [reader](crates/tacosgpu-core/src/gguf/)
  was one file of 761 lines; it is now a folder of eleven files of 19 to 153
  lines, listed in its `mod.rs`. [check_oracle.py](scripts/check_oracle.py)
  drops from 256 to 91 lines: the GGUF [writer](scripts/oracle_gguf_fixture.py)
  and [reader](scripts/oracle_gguf.py) each have a file.
- **Added** — [check_layout.py](scripts/check_layout.py) refuses a code file
  over 200 lines. Test folders are exempt; `matrix.rs`, `research/edge/lab.rs`
  and `research/edge/model_probe.py` are held at their length until TG-003.
- **No change of behavior** — the lines are moved unchanged. Only the
  visibility the split needs, the imports and one comment differ. `lib.rs`
  and the tests are untouched.
- **Applied** — second correction of [pull request 1](https://github.com/jeremienunez/tacosGPU/pull/1): branch
  `correction/tg-001-gguf-reader/pr-1-02`, cut from the feature at `83b850a`,
  proposed as [pull request 3](https://github.com/jeremienunez/tacosGPU/pull/3). Commits `aa54dee` (check, failing first),
  `9402b46` (reader), `f970e6f` (oracle), `598dfa2` (links and commands).
- **Evidence** — [CI run 51444651744](https://github.com/jeremienunez/tacosGPU/actions/runs/51444651744) for `598dfa2`: 26 mapped tests on
  x86-64, on native ARM64 and as WASM32 under WASI. Local runs are in the
  [validation record](icm/runs/s1-gguf-parser/03-validation.md).
- **In CI** — the `test` job runs `check_layout.py` since `9e26b6b`;
  [run 51454131307](https://github.com/jeremienunez/tacosGPU/actions/runs/51454131307) passed with it on both runners.
- **Order kept** — pull request 2 was merged into the feature first (`66a7792`)
  and this branch was brought up to date with it (`2bf78cc`). The conflicts
  were in this file, the backlog and two TG-001 records, none in code.
- **Next** — merge pull request 3 into the feature, run the validations of pull
  request 1 again; the merge into `main` is the owner's decision. Then TG-002
  on a new feature branch.

## 2026-12-23 — File and folder layout rule

- **Changed** — the owner added a layout rule to the convention:
  folders and files named in plain words after what they hold, readable by
  someone who does not program, and at most 200 lines per code file, very long
  test files excepted. Full text in [CONTRIBUTING.md](CONTRIBUTING.md), summary
  in [AGENTS.md](AGENTS.md). Same correction branch and same
  [pull request 2](https://github.com/jeremienunez/tacosGPU/pull/2).
- **Scope chosen** — the limit counts code (Rust sources, scripts, workflows).
  Documents, records and data are not counted. The owner can widen it.
- **Not compliant yet** — from TG-001: `crates/tacosgpu-core/src/gguf.rs` (761
  lines) and `scripts/check_oracle.py` (256), to be split on
  `correction/tg-001-gguf-reader/pr-1-02`. Older code: `matrix.rs` (258),
  `research/edge/lab.rs` (239) and `research/edge/model_probe.py` (267), listed
  under TG-003 in the [TODO](TODO.md).
- **Evidence** — documentation only. Registry, ICM and whitespace checks passed
  locally.
- **Next** — split the GGUF reader into a folder of small files on the second
  correction branch, without changing its behavior.

## 2026-12-23 — Branch convention and correction cycle

- **Changed** — [CONTRIBUTING.md](CONTRIBUTING.md) sets the branch names
  `feature/<task-id>-<feature-name>` and `correction/<task-id>-<feature-name>/pr-<id>`,
  the eight-step correction cycle and the engineering rules the owner asked for
  in the review of [pull request 1](https://github.com/jeremienunez/tacosGPU/pull/1).
  [AGENTS.md](AGENTS.md) carries the mandatory summary. The context map, the
  README, the shared engineering rules and the delivery contract point to it.
  `check_icm.py` checks the links of the new file.
- **Applied** — this change is the first correction branch,
  `correction/tg-001-gguf-reader/pr-1`, cut from the feature branch at `83b850a`
  and proposed as [pull request 2](https://github.com/jeremienunez/tacosGPU/pull/2) into
  `feature/tg-001-gguf-reader`. Commits `2aa5b74` (convention) and `f9c2d55`
  (link check).
- **History kept** — the earlier review fixes, `438b286` and `83b850a`, went
  straight to the feature branch before the convention existed. They are not
  rewritten.
- **Evidence** — documentation and one checker line, no Rust change. Registry,
  ICM and whitespace checks passed locally. The CI run is on pull request 2.
- **Next** — the owner reviews pull request 2. Then merge it into the feature
  branch, run the validations of pull request 1 again and merge the feature into
  `main`. TG-002 starts on its own `feature/tg-002-…` branch after that.

## 2026-12-23 — TG-001 review fixes: element count bound and WASM32 test run

- **Changed** — the five points of the owner's review of [pull request 1](https://github.com/jeremienunez/tacosGPU/pull/1).
  The [reader](crates/tacosgpu-core/src/gguf/) refuses a shape whose element
  count leaves `i64`, as `gguf.cpp` does at `868803eb`. G02 cuts its oversized
  values at the end of a tensor-less directory. [check_bdd.py](scripts/check_bdd.py)
  refuses a test name defined twice. The README counters read 26, 13 and 39.
  CI gains `wasm-test`, which runs the core tests as `wasm32-wasip1` with
  [wasi_runner.mjs](scripts/wasi_runner.mjs).
- **Why** — a Q1_0 shape of 2^63 elements or more passed `parse_directory`,
  because its packed bytes fit a 64-bit `usize`. One G02 case read the tensor
  entries as string elements and returned `StringTooLong` on WASM32.
- **Evidence** — [CI run 51441475451](https://github.com/jeremienunez/tacosGPU/actions/runs/51441475451)
  for `438b286`: 26 mapped tests on x86-64, on native ARM64 and as WASM32 under
  Node.js, plus the unchanged compilation check. Both defects were reproduced
  before the fix. Details and local runs, the minimum Rust version included, are
  in the [validation record](icm/runs/s1-gguf-parser/03-validation.md).
- **Limits** — the pull request is open, not merged. The WASM32 run is WASI under
  Node.js, not a browser. With a limit lifted to `usize::MAX`, a 32-bit target
  reports the limit's error where a 64-bit one reports `Truncated`; the
  [contract](docs/GGUF.md) says so. G01 stays planned.
- **Next** — after the merge, cut a new branch from `main` and scope TG-002's
  model work as a new run (pinned tokenizer and reference runtime, full-file
  read, G01).

## 2026-12-23 — TG-001 validated on ARM64, in review as pull request 1

- **Changed** — status only. [Gate 03](icm/runs/s1-gguf-parser/03-validation.check.md)
  passes and the [delivery record](icm/runs/s1-gguf-parser/04-delivery.md) is
  written. TODO, BDD matrix, README and development notes follow. No code change
  since `c870e3f`.
- **Evidence** — [CI run 51437360015](https://github.com/jeremienunez/tacosGPU/actions/runs/51437360015)
  for `efc96b4`: registry, oracle, ICM, 26 mapped tests, release builds and
  benchmark smoke runs on x86-64 and native ARM64, and WASM32 compilation.
- **Limits** — [pull request 1](https://github.com/jeremienunez/tacosGPU/pull/1) is open,
  not merged. G01 stays planned. WASM32 is compiled, not executed, and no 32-bit
  target ran the tests. Five older Rust files still differ from `cargo fmt`.
- **Next** — scope TG-002's model work as a new run: pin the tokenizer and a
  reference runtime revision, read the whole pinned file with `Gguf::parse`
  after its SHA-256 check, and compare shapes, offsets, types and scales with
  the reference (G01). The owner still has to choose the project license.

## 2026-12-23 — TG-001 bounded GGUF v3 reader (local branch, no CI run yet)

- **Changed** — [reader](crates/tacosgpu-core/src/gguf/) and its
  [contract](docs/GGUF.md). `Gguf::parse` validates a whole file and
  `Gguf::parse_directory` its first bytes. Both take caller-set limits and return
  typed errors. Tensors are found by name and lend their F32, F16 or Q1_0 bytes;
  a Q1_0 tensor opens as the existing `Q1Matrix`. Scenarios
  [G02 to G10](features/gguf.feature) run as [nine tests](crates/tacosgpu-core/tests/gguf.rs).
  The [oracle](scripts/check_oracle.py) rebuilds the reference file with its own writer.
- **Decisions** — the caller lends the index, one `usize` per pair and per tensor,
  so the core still allocates nothing. `GgufError` is separate from the kernel
  `Error`. The accepted subset is narrower than llama.cpp `868803eb`: version 3,
  UTF-8, rank 1 to 4, three tensor types, payloads laid back to back.
  [rustfmt.toml](rustfmt.toml) is new and applied to the new files only.
  [gguf_directory](crates/tacosgpu-core/examples/gguf_directory.rs) is a development
  example outside the original scope. The oracle now also runs on Python 3.9 and
  the registry reads every file in `tests/`.
- **Evidence** — [validation record](icm/runs/s1-gguf-parser/03-validation.md) for
  `c870e3f` on one Linux x86-64 machine: registry, oracle, 26 mapped tests with
  cargo 1.95.0 and 1.81.0, Clippy, release build, benchmark smoke runs and WASM32
  compilation all passed. 28 single-point alterations of the reader each fail a
  scenario. Read from its first 7 MiB, the pinned Bonsai directory lists 310
  tensors, requires exactly the pinned file size and agrees with the 308 lab offsets.
- **Limits** — native ARM64 has not run, so
  [gate 03](icm/runs/s1-gguf-parser/03-validation.check.md) is `fail` and there is
  no delivery record. Fixtures are synthetic. G01 stays planned: no payload, scale
  or tokenizer of the real model was checked. Five older Rust files still differ
  from `cargo fmt` (TG-003).
- **Next** — push `feature/tg-001-gguf-reader`, read the x86-64, ARM64 and WASM
  jobs of its CI run, then update gate 03 and write `04-delivery.md`.

## 2026-12-23 — LaTeX research reports

- **Changed** — [article sources](research/edge/paper/), figures generated from
  the existing data, BibTeX, a PDF workflow and [agent guidance](AGENTS.md).
  The full report uses LaTeX. The Markdown edition remains available on GitHub.
- **Evidence** — [PDF build](https://github.com/jeremienunez/tacosGPU/actions/runs/51401967662),
  [core CI](https://github.com/jeremienunez/tacosGPU/actions/runs/51401967611)
  and [archive validation](icm/runs/edge-paper/03-validation.md) for `10012b3`.
- **Limits** — internal technical report. No new device measurements, code paths
  or model-quality claims. Regeneration checks the tables and figure inputs.
  Review the narrative separately if the data change.
- **Next** — continue [TG-001](icm/runs/s1-gguf-parser/01-scope.md) with bounded
  GGUF v3 directory parsing and adversarial fixtures.

## 2026-12-23 — Edge study for TG-002/008/009/010/015

- **Changed** — [isolated lab](research/edge/README.md), [decision report](research/edge/RESULTS.fr.md),
  experimental workflows, measured data, reproducible simulation and [validation record](icm/runs/edge-q1/03-validation.md).
  The core and the BDD registry are unchanged.
- **Decision** — prototype F32 LUT8 with 128-column tiles and 1,024-row
  panels on the vocabulary head. Treat Q8 groups of 16 as a memory candidate
  and groups of 8 as a second option. Keep the scalar and FP16 references.
- **Evidence** — [paired CPU and Chrome runs](https://github.com/jeremienunez/tacosGPU/actions/runs/51393436233),
  [verified checkpoint and two document splits](https://github.com/jeremienunez/tacosGPU/actions/runs/51394689722),
  10 numerical tests and [green core CI](https://github.com/jeremienunez/tacosGPU/actions/runs/51394689893).
  Q8/16 reached 1,009 of 1,024 top-1 matches on the second pair, exactly the
  minimum. Some individual documents fell below target.
- **Limits** — lab offsets and segmentation are model-specific. Guard against
  F32 overflow before enabling reordered arithmetic. Mobile, WebGPU, free
  generation, actual peak memory and energy still require measurement.
- **Next** — [TG-001](icm/runs/s1-gguf-parser/01-scope.md), implement bounded
  GGUF directory parsing and adversarial fixtures. Do not copy lab offsets.

## 2026-12-23 — Agent workflow and GGUF scope (Unreleased)

- **Task:** establish a persistent project handoff; prepare TG-001.
- **Changed:** agent entry points, context map, prioritized TODO, ICM stage contracts,
  initial GGUF scope, ICM consistency check/CI, and corrected README/BDD status.
- **Decision:** lightweight ICM around the existing Rust crates; no source-tree
  reorganization or runtime dependency. One active work item; separate validation
  from implementation. Use the existing Q1_0 payload view, not a new quantization format.
- **Verified:** TG-001 scope covers G01/G02 and explicitly distinguishes synthetic
  fixtures from actual model loading. Local `check_icm.py`, `check_bdd.py`,
  `check_oracle.py` and `git diff --check` passed. Three negative ICM checker
  cases rejected out-of-order stages, missing outputs and missing evidence.
  The runtime baseline below is unchanged; cargo/rustc were unavailable locally.
  See CI for the commit containing this entry for new runner evidence.
- **Not verified:** no new parser implementation or real-model boot; no device
  performance claim. The scope pass is not a Rust test pass.
- **Next:** implement the bounded reader and synthetic fixtures using
  [TG-001 scope](icm/runs/s1-gguf-parser/01-scope.md) and the
  [implementation contract](icm/02_implementation/CONTEXT.md).

## 2026-12-23 — Verified development baseline

- **Commits:** [bootstrap 2e845d6](https://github.com/jeremienunez/tacosGPU/commit/2e845d696bc85f791a29b12d0c5827a0628a55db),
  [ARM64 CI 406ce7e](https://github.com/jeremienunez/tacosGPU/commit/406ce7e01fae7bec8dd81f9dfcddcf08732a4518),
  [Q1_0 payload 5c45f09](https://github.com/jeremienunez/tacosGPU/commit/5c45f0954a974cd5a6a2d7660c4b03c042cbf4f3).
- **Changed:** initial scalar and integer binary/ternary GEMV, bit-plane/popcount
  candidate, memory ledger, median benchmark, BDD registry and mathematical oracle;
  Q1_0 borrowed block decoder and F32 projection.
- **Decision:** internal synthetic layouts and actual GGML Q1_0 are distinct;
  tensor payload dimensions and byte range are supplied by the caller. No claim of
  file-level GGUF support. Preserve portable reference kernels and avoid unsafe.
- **Verified:** [CI run 51383659847](https://github.com/jeremienunez/tacosGPU/actions/runs/51383659847)
  is green at `5c45f09`: Rust workspace tests, release build and binary/ternary
  microbench smoke on Linux x86-64 and ARM64, plus WASM32 compilation. 17 of 31
  BDD scenarios executed; 14 planned. Python registry and mathematical oracle passed.
- **Open:** full GGUF parser, pinned real model/hash, approval of project license,
  formatting/lint results, actual model inference, real hardware measurements,
  optimized NEON/WASM SIMD/WebGPU and mobile backends.
- **Next:** TG-001 — bounded GGUF directory parser; retain independent fixtures
  and do not close real-model acceptance before testing the actual model.

## Entry template

Prepend an entry with date, task ID, commit/PR/evidence link if available,
changed files or behavior, decisions (and why), commands/results, unverified
items or blockers, and one next action with path. Use actual measurements only.
If the commit is being created, link the run artifact and identify the enclosing
commit instead of inventing a hash. Do not erase existing entries.
