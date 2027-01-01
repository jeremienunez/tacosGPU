# The plan of a model, checked against its reference

Run on 2027-01-01 at `00f6b95`, which brings `main` into the branch. The last commit that changes
the crate is `230d180`. The workspace was tested on a remote Linux x86-64 machine, the rest on the
desk computer: Linux x86-64, Rust 1.100.1 and Node 24.15.0. This slice counts: no browser ran it,
and no speed is recorded.

| Check | Result |
| :--- | :--- |
| `cargo test --workspace --locked --offline`, Rust 1.100.1 and 1.81.0 | 263 pass with each, 38 are ignored: they need a model file |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo build --workspace --release --locked --offline` | pass |
| the core in 32-bit WebAssembly: `cargo check`, then its tests under Node, with each of its two tables of characters | 166 pass, 14 are ignored: they need a model file |
| the tests of this crate in 32-bit WebAssembly under Node | 31 pass, 4 are ignored |
| the record of the plans, compared by [its command](../../../docs/WEBGPU.md#where-the-expected-values-come-from) | up to date |
| `scripts/tests/test_gpu_plan.py`: the totals, the plan that the 1.7B had, the zones, the shaders, the bindings | pass |
| `check_bdd.py`, `check_oracle.py`, `check_icm.py`, `check_layout.py`, `check_literals.py`, `check_conjectures.py` | pass |
| the other steps of the [hosted checks](../../../.github/workflows/ci.yml), replayed here | pass: 54 steps in Python; under Node, 49 tests of the prefill laboratory, 41 of the web module, 8 of the projection, 6 of the banners |
| 336 faults planted one at a time in a copy, at `230d180` | 324 fail a test, 2 stop the compiler, the 10 others are below |
| 62 more after a second reading, at the same commit: the widths of the rows, every number written in the thirteen shaders, every binding of the kernels of the 1.7B | 34 fail a test, the 20 bindings among them; the 28 others are [left open](#left-open) |
| each commit of the branch alone: format, lints, tests | pass, but for two that are red on purpose: `10504a1` and `311d8dd` hold a test before its correction, `76fe183` and `adf7601` |

Each line of the record is compared with the plan, in both directions: for the 1.7B, the 2B, 4B,
9B and 27B files and the two small models, at 512 to 8,192 tokens and at the context that each file
declares. At 512 tokens the 1.7B keeps the 360,846,312 bytes that it had.

In WebAssembly, 32 bits cannot address the 27B file, nor an invented table of 2^30 rows: the reader
of the file refuses them before any plan. Four tests read the shaders on the disk, which WASI does
not give, and are ignored there by name.

## On a card

Nothing in the repository drives a card yet. A native program kept outside it, with the executor of
the next slice, ran the thirteen shaders on the NVIDIA card of the desk computer, an RTX 5070 Ti
Laptop. They are those of `43f0620`, the last commit that changes one.

| The two small hybrid models | Against their [record](../../../fixtures/hybrid/README.md) |
| :--- | :--- |
| the choice after each start of the text, then the text that follows | the same tokens |
| the scores of the last token | within 1.2 × 10⁻⁷ of the largest |
| the memories of the recurrent blocks | within 3 × 10⁻⁷ of the largest |
| the whole context, at one then at sixteen tokens for each submission | the same tokens as each other |

The real files ran there too, after the last change of a shader, with activations rounded to 8 bits
and the executor as it stood between `62c159c` and `e0807de`, two commits of a branch that may
still be rewritten.

| Real file | Prompt | Context | Tokens chosen |
| :--- | :--- | :--- | :--- |
| 2B, 4B and 9B | 600 tokens | 1,024 | 48 of 48 for each, those of the reference |
| 4B, sixteen tokens for each submission | the same | 4,096 | 48 of 48, and the same last scores as at 1,024 |
| 1.7B | 2,593 tokens | 4,096 | 4 of 4, those of the [recorded reference](../../../fixtures/bonsai-1.7b/long_reference.tsv) |
| 1.7B | 14 tokens | 512, then 2,048 | 160 of 160, and the same last scores at both |

The reference of the hybrid files is the llama.cpp of PrismML (build 12397) on CUDA, with the same
files. That of the 2,593 tokens is llama.cpp on a processor. The program that gave the 160 tokens
of the last line was not recorded: **its origin is to be specified**. The 1.7B calls two of the
thirteen shaders, and five that come with the next slice. The 27B file did not run.

In all these runs the keys and values of a block hold in one piece. So the three entries of the
attention that read several pieces (`score`, `share` and `mix`) have not run on a card.

The 1.7B was compared on a card made in software, with the weights of its real file and the code of
`2757835`. After each call of its plan, every row holds the same bits as with the shaders that the
page has today: 34 million words, none different.

## Faults that no test sees

| Fault | Why it stays |
| :--- | :--- |
| the groups of the row of a token, rounded down | no effect: a table has a multiple of 128 columns, and a group takes 128 |
| the three kernels of the attention, listed in another order | nothing reads this order: each call names its own |
| a count of groups cut at 32 bits | the count that it comes from is refused before |
| the name or the setting of a size past 64 bits, in five places | out of reach: a file gives its figures on 32 bits, and its reader has counted each tensor on 64 |
| the setting of a whole context past 64 bits | it would take about two million blocks |
| a piece of keys and values that is not a whole number of stripes | **not tried**: the size of the pieces goes with W108 |

## Left open

- **W108, the keys and values that follow a text**, came with the
  [third slice](#the-keys-and-values-that-follow-a-text).
- No page and no program runs the plan. Until the next slice a page opens the 1.7B alone, at 512
  tokens, and reads the constants of [resident.rs](https://github.com/jeremienunez/tacosGPU/blob/1b22feeeac234d86c6550b3bb0c6e2fb8c99f9e5/crates/tacosgpu-web/src/resident.rs):
  they leave with the first commit of that slice.
- The refusals of the 1.7B name its buffers (`qkv`, `gateUp`, `head`), not the tensors of its file.
- **Two holes in the tests**, found by a second reading, and no error in the code. They let 28 of
  the 62 faults pass.
  - Two widths in the plan of the 1.7B: that of a packed row, when the queries or the hidden row
    are wider than the feed-forward layer, and that of the widest row, when it is the hidden row.
  - 26 numbers written in the shaders. Four are lengths that Rust counts too: `TOGETHER` in
    `choice`, `TOGETHER` and `PACKED` in `product`, `BEFORE` in `embedding`. No test here holds the
    two together. The 22 others serve the arithmetic of the shader, such as a threshold or the bits
    of a number: only a run on a card can show them.

  The tests of the next slice see the two widths and the four lengths: the six faults were planted
  again there.
- **The 1.7B in 8 bits on that card.** A small model of its family, whose activations are rounded to
  8 bits, chooses the same tokens as on the processor. At 18 places of 94 the gap of its scores,
  4.6 × 10⁻² at most, is not explained yet. On the card made in software every gap is explained.
  Without rounding, the scores are within 2.7 × 10⁻⁶. The next slice carries this.
- With `separate`, every buffer that changes is bound as written. What it costs is not measured.
- The [hosted checks](../../../.github/workflows/ci.yml) do not run the command of the record, its
  test, or the plan in WebAssembly. All three were run here by hand. They join the workflow with
  the native program on a card, in a slice of its own.
- The command line is not touched: its recorded commands were not run again.
- The [table of the scenarios](../../../docs/BDD.md) does not show W97, W108 and W117 to W131 yet.
  It follows with the next slice.

## The kernels and the page

Second slice, run on 2027-01-01, in Chrome 159 on an NVIDIA RTX 5070 Ti Laptop, by Vulkan. No
speed is recorded here. The trials of a card are run by hand, and no hosted workflow starts them.

### In Chrome

Recorded requests, the 56 of the bench, are compared with the CUDA runtime of the laboratory. The
activations are rounded to 8 bits by groups of 32. The 56 requests run at a context of 512, the
long requests at a context of 2,648.

| Trial | Result |
| :--- | :--- |
| 9B, the 56 requests | 56 of 56 the same |
| 4B, the 56 requests | 52 of 56 the same. Four gaps: two near ties, and two over the threshold, told below |
| long requests, 4B | 4 of 4 the same |
| long requests, 9B | 4 of 4, then 6 of 6 on a new set: 463, 490, 501, 520, 600 and 2,600 tokens read, 48 written at most. They end before the former context of 512, after it, and at the last place of 2,648 |
| 1.7B, [generation trial](../../../web/gpu/tests/generation.mjs) | the recorded 128 tokens at 512 tokens, and the same at 2,048 and at the 32,768 of the file. Loss of the card, refusal of a budget of one byte less and an abort pass |
| 27B | refused, `ModelTooLarge`: the file passes what a 32-bit WebAssembly module addresses |
| the whole site and the offline page | all their trials pass |

Where the reference gives a token that ends a text, the page does not give it.

The four gaps of the 4B:

- two are near ties for CUDA itself, with margins of 0.0226 and 0.0055;
- two are over the threshold of 0.05, with margins of 0.0850 and 0.0656, and **their cause is not
  proved**. There the exact processor of the engine, with the rounding of the card then without
  rounding, chooses the token of CUDA, with margins of 0.030 to 0.055.

What is known of these two:

- on 64 places of one answer, that processor moves the margins of CUDA by 0.036 in the middle and
  0.122 at most. The card moves them by 0.035 in the middle, and 0.21 at most on 128 places;
- at the gap of 0.0656, that processor was run twice more, each product changed by its last bit at
  most. Its margin of 0.030 became 0.014, then −0.026: the second time it chooses the token of the
  card. So a last bit is enough to part there. It was not tried at the gap of 0.0850.

[The judge](../../../web/gpu/tests/requests.mjs) has three classes: near tie (margin below 0.05), as
far as the rounding moves it (below 0.1222), and to explain. Only the last one fails.
**The threshold of 0.1222 was measured after these two gaps were seen.**

### Proofs of a card

[card-browser.mjs](../../../web/tests/card-browser.mjs) holds the small models to the processor.
[The guide](../../../docs/WEBGPU.md#the-proofs-on-a-card) gives the figures and the bounds.

| Scenario | Result |
| :--- | :--- |
| W58, each call beside the processor | within the bounds. 14 planted faults are seen. The one that takes the head for its group changes nothing for the second hybrid: the first one sees it |
| several pieces | with the keys and values of a text in three pieces, every call stays within the same bounds: up to 12,693 calls and 10,785 rows for one model. Each text compared has the scores of one piece, to the bit. So the entries of the attention that read several pieces have run on a card |
| W59, several contexts | the scores of 11 texts have the same bits at each context tried: from 135 to 262,144 places for the first hybrid, from 31 to 262,144 for the second, from 135 to 4,096 for the dense model |
| W61, equal scores | 167 rows, of 1 to 151,669 scores, give the token of the processor |
| W62, values that are not finite | the fault is the right one on 190 rows of scores. A value spoiled in a score, a state or a convolution, 252 cases, stops the text with the error. With the rotations of one place spoiled, 33 cases, the text stops when it reaches that place, and the next answer is right |
| W63, rounding to 8 bits | 32,800 groups, to the bit, and 72 cases for each of the four kernels that raise a fault. It does not cover the packing of the 1.7B without rounding, which `small-dense-int8` holds to a step of 10⁻³. The planted faults are seen. The limit once written for W62 is lifted: the guards of W63 cover it |
| W64, ternary table | 4,878 rows of 2,176 values have the exact products, by each of the four ways to write them. The planted faults are seen |
| W49, a card without room | each buffer is refused in turn, 114 for the small hybrid and 16 for the small dense model: the model is not opened, the reason has the bytes of the buffer and the total, and the rest is given back. Room found missing later: 4 times before the model is ready, 5 times in its answer. On a card just large enough, 32 places are refused by the name `context`, 16 places answer well, and one byte less is refused |
| W50, a card that is lost | the device is destroyed after each demand: for the hybrid 115 losses before the model is ready and 29 in the answer, for the dense model 58 and 22. One end only, `Lost`, the tokens given are the start of the right answer, and all is given back. A closing that is wanted, at 8 places of an answer, says nothing and asks nothing more |
| W49 and W50, six faults planted in `web/gpu/card.mjs` | all seen |
| W65, the processor then the card | 14 requests on each of two small files have the same tokens, the same text and the same end, by 1 and by 16 tokens for each submission. They end at the quota, at the end of the text and at the one of the context, and two are refused |
| W65, seven faults planted | five are seen. Two are not: the place of a value in its stripe, and the order of two equal scores. W58 and W61 hold those |

The 26 proofs of the page were run again together at the head of the slice, with no figure changed.

W65 runs `Processor` and `Graphics`, the two models of the web module, in the page of the proofs and
not in the worker, which takes the published files alone. It covers the family of the 1.7B under the
rule `float`: the processor of the module serves no hybrid file.

W49 and W50 go through the executor and `BrowserCard`, not through the worker. The loss of the card
seen through the worker is held by [the generation trial](../../../web/gpu/tests/generation.mjs):
`DeviceLost`, and no token twice. The refusal of memory through the worker is held by the
[Node tests](../../../web/tests/card.mjs) alone, on a simulated device.

W48, W51, W55 and W56 pass in Chrome on the same card: a file that changes while it loads, the
reason for each way that is closed, requests in turn and an answer that comes too late.

### The bench and the hosted checks

The [bench](../../../research/hybrid/bench/README.md) opened the built module for one short trial of
the 1.7B in Chrome, on the card and on the processor: both finish, and both give the same 8 tokens.
It is a trial that the module runs in the bench, not a measure.

The commands of the hosted workflows that this slice can change were run on the same computer, at
the head of the slice: the Python checks and records, the workspace under Rust 1.100.1 and 1.81.0,
the analyzer, the three web modules, a build whose memory is capped, the offline page, the site, and
the tests in WASI. One test failed and was corrected: under a cap of 128 MiB it asked the module of
a card to refuse the 1.7B, as the processor does. That module takes the file piece by piece and does
not keep it in its memory. Each of the 54 commits before this record also builds and passes the quick
checks alone.

ARM64 is run by the hosted workflow alone.

### Where the text approved is not followed to the letter

| Scenario | What differs |
| :--- | :--- |
| W57 | The scores are not compared to the bit with the witness of the laboratory. The small models are compared with the processor, the large ones by their tokens and their margins |
| W66 | The processor takes over only without a usable card, and only for the file that it serves |
| W55 | With eight tokens for each submission, only the last scores can be seen |
| settings | `activation-group` exists on the side of the card. The crate `tacosgpu-core` is outside this slice and does not read it there |

### Left open by this slice

- For a hybrid file, the web module asks for `activation-group` with the rule `float` too, which
  has no use for it. The command line refuses that pair.
- The keys and values that follow the text (W108) came with the
  [third slice](#the-keys-and-values-that-follow-a-text).
- The pages open the 1.7B alone. The module of a card takes the hybrid files.
- The 1.7B with activations rounded to 8 bits, in the native program on the card: 18 places of 94
  were not explained. The first slice says that on the card made in software every gap is explained.
  That is true of a text in one piece. In two pieces, the search of the native program leaves 14
  places without explanation. The judge of Chrome, which reads the side of each rounding on the
  card, leaves none on the RTX.
- The two gaps of the 4B that are over the threshold: their cause is not proved, and the bound that
  lets them through was measured after they were seen. The owner says whether that is enough.
- No phone ran. No speed is claimed.

## The keys and values that follow a text

Third slice, 2027-01-01. The trials of a card ran by hand, in Chrome on an NVIDIA RTX 5070 Ti Laptop.
W109 ran in Chrome 159.0.8154.112. No speed is recorded.

| Check | Result |
| :--- | :--- |
| the hosted commands that this slice can change, run on the same computer | pass: the workspace under Rust 1.100.1 and 1.81.0, 324 tests each, W108 among them; the analyzer, the Python checks and records, the three web modules, a build whose memory is capped, the offline page, the site, and the tests in WASI |
| a short trial in the [bench](../../../research/hybrid/bench/README.md), 1.7B in Chrome | passes on the card and on the processor, with the same 8 tokens |
| each of the eight first commits alone | builds, and passes the quick checks |
| the record of the growth, compared by [its command](../../../docs/WEBGPU.md#where-the-expected-values-come-from), and `scripts/tests/test_gpu_room.py` | up to date, pass |
| `check_icm.py`, `check_bdd.py`, `check_layout.py`, `check_literals.py`, `check_conjectures.py` | pass |

### The real files

| Trial | Result |
| :--- | :--- |
| 1.7B at a context of 512, 128 tokens | the digest of the recorded tokens, with the 19 submissions and the 17 readings that it has when all the places are there. The card holds 302,126,056 bytes at the end, where the whole context takes 360,846,312 |
| 1.7B at the 32,768 tokens of its file, 384 tokens read and 128 written | the recorded tokens. 438,244,328 bytes on the card, where the whole context takes 7,778,276,328 |
| 4B at the 262,144 tokens of its file, four short requests | 4 of 4 like CUDA, 128 tokens each. At most 1,240,826,244 bytes, where the whole context takes 18,387,140,996 |
| 9B at the 262,144 tokens of its file, the same four | 4 of 4 like CUDA. At most 2,511,265,540 bytes, where the whole context takes 19,657,580,292 |
| 4B, the 56 requests and the long ones | 52 of 56, with the same four gaps as in the [slice before](#in-chrome), and 4 of 4 |
| 9B, the 56 requests and the long ones | 56 of 56, and 6 of 6 |
| the offline page and the site | their trials pass with the 1.7B on the card: the page alone on the disk, and the 29 scenarios of the site, one of which goes on to the processor |

### The proofs of the growth

They use the small models. [The guide](../../../docs/WEBGPU.md#the-proofs-on-a-card) says how they
run.

| Scenario | Result |
| :--- | :--- |
| W109, a text whose places come on the way, then the same with all of them there | the same tokens, and the same bits in the scores of each. In three pieces: 131 tokens for the first hybrid, 27 for the second, 131 for the dense model. In one piece: 16, 16 and 124 |
| W109, the memory | the card holds 3 to 6 sizes in turn, never less than the places of the text, never more than twice as many |
| W109, a copy planted 16 bytes short | seen: the scores change from the next token on |
| W49, a buffer refused at the opening | 114 refusals for the first hybrid, 16 for the dense model. The reason has the number of bytes |
| W49, a buffer refused while the text goes on | 6 buffers come for the first hybrid. Without one of them, 5 answers are whole, with fewer places or with pieces that stay apart, and 1 stops with the reason |
| W49, a card with room for 1 to 16 places | after a prompt of 5 tokens, none of the 8 tokens asked for comes with up to 4 places. Each place from the fifth on gives one more, until the 8 are there. When some are missing, the reason names `context` |
| W49, a smaller context after a refusal | on the largest card that cannot open 32 places, 32 are refused by the name of `context`, then 16 open. There the dense model gives its 8 tokens; the first hybrid has no room for the whole prompt, and says so |
| W49, room found missing later | 5 times before the model is ready and 11 times in its answer for the first hybrid, 5 and 5 for the dense model |
| W50, a card that is lost, during a growth too | 116 losses before the model is ready and 50 in the answer for the first hybrid, 59 and 22 for the dense model |

### Left open by the third slice

- ARM64 is run by the hosted workflow alone.
- On a real hybrid, no text was led past the memory of the card: the small models alone show that it
  ends with `memory`, on a card made smaller for the proof.
- Room that the driver finds missing after it has granted it ends the text as a fault of the card,
  not as `memory`. The model is then to be opened again.
- While a block is copied, the card holds one piece of it more.
- Keys and values stay in 32 bits. No phone ran. No speed is claimed.

### Corrected after the merge

Pull request 92 added the end `memory` to the types of the web module. The example that uses these
types, `web/tests/api.mts`, still expected three ends, so the check of the types failed on `main`. It
was a command to run by hand: it was not run for that pull request, and no hosted job knew it. Nothing
that runs was wrong.

| Check, on `correction/tg-013-kv-follows-text/pr-92` | Result |
| :--- | :--- |
| `npm run types --prefix web/standalone`, TypeScript 7.1.2, on the example of `main` | fails: `"memory"` is not assignable to `"context" \| "eos" \| "limit"` |
| the same, on the corrected example | pass, with the example of the projection |

`npm test --prefix web/standalone`, which the hosted checks run on every pull request, now begins with
this command.

## The kernels that read a batch

Fourth slice, 2027-01-01. The proofs of a card ran on the same computer, on an NVIDIA GeForce RTX 5070 Ti
Laptop GPU through Vulkan, then on the card that Vulkan makes in software (llvmpipe, LLVM 22.1.2). Release
build with Rust 1.100.1. No speed is recorded.

| Check | Result |
| :--- | :--- |
| [the judge](../../../crates/tacosgpu-native/tests/judge.rs), 38 proofs on each card | 76 of 76 pass, none ignored. 33 were there before: the shaders of one token changed, and their results did not |
| `batch-by-place`, the kernels that take the rank of a token | for each token of a batch, the words of one call for that token |
| `batch-together`, the convolution, the recurrence and the place of the text | the rows and the memories that one call for each token leaves |
| `batch-packing` and `batch-product` | the signed bytes, then the products, word for word |
| `batch-faults` | the smallest place whose value is not finite is kept |
| the hosted checks of « Core correctness », on the last commit of the code, before the pull request | pass |
| `check_icm.py`, `check_bdd.py`, `check_layout.py`, `check_literals.py` | pass |

The same words as one token are shown on these two cards alone: WGSL lets each card round in its own way.

### Left open by the fourth slice

- No plan lays a batch: no answer and no speed changes, and W76 to W82 are not marked.
- The real files were not run again on a card with the changed shaders of one token. The small models were.
- The proofs of a card did not run to their end in Chrome, where the same shaders go through another translator.
- `dot4I8Packed` is a feature of the language of the shaders, which a card may lack. The plan has to ask for it
  before it lays a batch: that is for the next slice.
- The hosted checks start no proof on a card.

## Reading a prompt by batches

Fifth slice, 2027-01-01. Its parts were tested by their authors, each on its own branch. They were then
gathered with the conversation of the hybrid models, the home page and the format of the KV cache.

| Check | On which state | Result |
| :--- | :--- | :--- |
| the tests of the graphics card and of the web module, W79 to W82, W135 and W136 among them | each part, by its author | pass |
| W76 to W78, the two small hybrids read by batches of 2, 8, 13 and 32 tokens | the proofs, on the card that Vulkan makes in software (llvmpipe) | the bits of one token at a time |
| faults planted in the order of the memories, the place of a token, the end of a prompt and the row that an attention reads | the same | each is seen |
| the workspace with all its targets | the gathered code | compiles |
| `check_bdd.py`, `check_layout.py`, `check_literals.py`, `check_icm.py` | the gathered code | pass |

The tests of the gathered code are left to the hosted checks of the pull request.

### Left open by the fifth slice

- W76 to W78 have not run in Chrome nor on an NVIDIA card. "To the bit" holds for the software card alone.
- No real file was read by batches by this code, and no speed is measured. The gain that a
  [trial on a phone](../../../research/phone-chrome/RESULTS.fr.md) saw came from a prototype.
- A full batch of 32 did not run: the context of the small models leaves 31 known tokens.
- The list of calls that a card keeps for each length of batch is counted, not measured.
- A value that is not finite inside a batch is judged kernel by kernel, not on a whole model.
