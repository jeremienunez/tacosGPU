# The plan of a model, counted before anything is created

The expected values came first. `5ecffcf` is a Python reference of every buffer, kernel, call and
binding of the seven models, counted from their configuration records alone. `d20ec5e` holds the
scenarios, and `69ace12` reads the thirteen shaders and finds in them what the reference says.
`3271e97` is the plan in Rust. Each scenario then got its test. Last, `2757835` brought the 1.7B
to the objects of the hybrid files.

| Where, in `crates/tacosgpu-gpu` | What |
| :--- | :--- |
| `src/card/` | What a card offers, under the names of the WebGPU standard. |
| `src/kernel/` | One object for each computation. It alone knows its shader, its constants, its groups, its bindings and the sizes that it takes. |
| `src/hybrid/`, `src/dense/` | The two families, laid out alike. A stage owns the weights and the memories of a part of a block, and orders its kernels. |
| `src/plan/` | Counts, compares with the offer of the card, and refuses by name. It knows no model, no browser and no driver. |
| `kernels/` | Thirteen shaders, from the prototype of the hybrid files, with every dimension left open. The 1.7B uses two of them. Five more, for its binary tables and its striped keys, come with the next slice. Nothing in the repository runs them yet. |

[The guide](../../../docs/WEBGPU.md#the-plan-of-a-whole-model) gives the refusals, and says where
to add a kernel, a format of weights, a kind of block, a family or a setting.

## What the tests and the review corrected

Each time the test was written first and seen failing.

| Found | Corrected |
| :--- | :--- |
| The gains of the 1.7B stand in one buffer, one zone for each block, laid side by side. A file whose heads have 16 values was refused: its zones started at odd multiples of 128 bytes. | `76fe183`: a zone starts at a multiple of 256, where every card lets one start, and what is left between two is counted. The 1.7B keeps its bytes. |
| The plan also asked the card for its own alignment. | `42f7e70`: no zone needs it, so nothing is asked. |
| The rule of activations said that it changes the calls and the limits. It changes the kernels alone. | `adf7601`. The test compares two plans part by part: a setting that says too much fails as one that says too little. |
| A refusal named the context and no other setting. `steps` also gives the size of two buffers. | `28aa2dc`: a buffer knows the setting that it follows. |
| A size past 64 bits was refused without a name. | `5ff361a`: the refusal names the buffer or the kernel, and the setting. |
| Two calls of one entry with other constants bore one name. | `919ad33`: the second takes a rank, `gate:2`, and each call runs the kernel of its size. |
| Some sentences were hard to follow, or gave amounts without their unit. | `c313266`: the refusals are held word for word. |
| The size of a model passed the [check of numbers](../../../scripts/check_literals.py) once it had a name: `const WIDTH: u64 = 2560;`. | `9103392`: the constants of this crate and of its shaders are listed with their reason, and one that is not listed fails. |
| A table of 2^32 values or more was accepted, and its shader, which counted the values on 32 bits, read the row of another token. No admitted file is as large. | `43f0620`: the shader finds a row by the blocks of its table. |

Twelve planted faults still passed every test, most of them in the rows of the 1.7B: a gain that
loses the name of its block, a table that reads planes where its row holds sums. `230d180` corrects
no code and adds the tests that see them.

## The 1.7B takes its kernels from the same place

Its plan first followed the shaders that the page has today: each kernel received the whole memory
of the text, the arena, and found its rows there by offsets that the plan did not show. `2757835`
gives each call the rows that it works on.

- **Every row has a zone**, in the arena or in the buffer of the gains. The record lists them, and
  the tests follow a row from the call that writes it to those that read it.
- **No kernel belongs to a model.** The norm, the choice of a token and the step to the next one
  are those of the hybrid files. The others are named after what they compute: `binary` for tables
  of one sign for each weight, `striped` for keys laid by stripes of 32 places.
- **Two shaders changed for it.** The norm raises the fault of the text when its squares have
  no finite sum, as the shader of the page does: the one of the hybrids left a row of zeros. The
  first choice compares 512 scores in a group instead of 256, so that the 1.7B still asks for 512
  groups at most.
- **A card follows the use of a whole buffer.** It refuses a call that reads one zone and writes
  another of the same buffer. The test of W126 let that pass, and now fails on it. The plan of this
  family binds as written every buffer that changes.

| Size | Before | Since `2757835` |
| :--- | ---: | ---: |
| 1.7B at 512 tokens, in all | 360,846,312 bytes | the same |
| arena of the 1.7B at 2,048 tokens | 917,504 bytes | 851,968 bytes |
| best scores of the 2B, 4B, 9B or 27B | 7,760 bytes | 3,880 bytes |
| asked of a card by the 1.7B | 128 lanes, 1,024 bytes of group memory, 5 bindings | 256 lanes, 2,048 bytes, 6 bindings |

Every card offers what the last line asks.

## Choices made on the way

- **A place, and no more.** The plan says what one token keeps in each block, and how large a piece
  may be. Who holds the pieces, in which format and how they grow is decided apart (W108). The
  reference had begun to count this growth: `521e93f` takes it out.
- **The alignment is that of the standard, not of the card at hand.** The same file gives the same
  buffers on every card.
- **A budget is judged on what is created.** The kernels of the 1.7B lay 32 places together: a
  context of 33 takes 64, and both amounts of a refusal count them.
- **A buffer read, then written.** The plan of a hybrid lists those that a pass reads and then
  writes. With `separate`, every buffer that changes is bound as written: some drivers give stale
  values otherwise. What this costs in speed is not measured.

No dependency is added, and no unsafe code.

## The kernels and the page

The second slice, on `feature/tg-013-card-executor`. One piece of code follows the plan, and the
web module of a card uses it.

| Where | What |
| :--- | :--- |
| `crates/tacosgpu-gpu/src/run/` | What an executor asks of a card, and what follows a plan on it: it opens the model, lays the file, computes the tokens and decides where a text stops. |
| `crates/tacosgpu-gpu/src/weights/` | What a block of the file becomes on a card, for each format. |
| `crates/tacosgpu-gpu/kernels/` | The five shaders that only the 1.7B calls join the thirteen of the plan. The build puts them all in the program. |
| `crates/tacosgpu-web/src/` | The file read by pieces and proven, the settings by their names, the worker's answer on any executor, the account of a request, and the card of a browser. |
| `web/gpu/` | `find-card.mjs` says which card serves. `card.mjs` drives it. |
| `web/` | One set of exports for both ways of computing. The site and the offline page ask for the same plan. |

`device.rs` and `resident.rs` of the web module are gone. The page no longer has a plan written by
hand. The [files of the former page](../../../docs/WEBGPU.md#files-of-the-former-page) stay for the
prefill laboratory alone.

[The guide](../../../docs/WEBGPU.md#a-plan-followed-on-a-card) says what a card is asked, how a
file is laid, how tokens are computed and what each fault leaves behind.

### What the tests and the review corrected

| Found | Corrected |
| :--- | :--- |
| A file that announced an absurd width made the engine compute 4 GiB before it was refused. | The plan counts these rows. The model computes them when they are written. |
| `lanes` other than 16 was taken for a ternary file, whose kernel has no other way, and changed nothing. | It is refused. |
| A refusal named the buffers of the 1.7B, not the tensors of its file. | It names the tensors that the buffer holds. |
| A file that the plan did not fit was refused after the card was opened. | It is refused before. |
| The tokens chosen before a place with a value that is not finite were lost. | They are given, then the text stops. |
| A request that was given up could still hand over a token or an answer. | Nothing of it is given. |

## The keys and values that follow a text

The third slice, on `feature/tg-013-kv-follows-text`. The plan came first, with its Python reference,
then the code that follows it, the web module, and the proofs on a card.

| Where | What |
| :--- | :--- |
| `crates/tacosgpu-gpu/src/plan/` | `growth.rs` gives the places that a text starts with, those of each growth, and what each block adds and copies. `totals.rs` gives the bytes of the card for any count of places. |
| `crates/tacosgpu-gpu/src/run/` | `growing.rs` takes the new pieces and joins them. `pieces.rs` holds them, block by block. `on_card/text.rs` asks for places before the submission that needs them, and ends the text when there are none. |
| `crates/tacosgpu-web/src/` | The end `memory`. In the account, `card.bytes` is what the card holds now, and `card.whole` what the whole context would take. |
| `web/gpu/card-buffers.mjs` | The buffers of a browser: taken, copied, given back. |
| `web/site/chat/dialogue.mjs` | A full card is treated as a full context: the oldest exchanges leave, and the page says why the answer stopped. |
| `scripts/gpu_room.py` | The reference of each step, for the pinned models. |

[The guide](../../../docs/WEBGPU.md#the-keys-and-values-that-follow-a-text) says when the places come,
and what happens when memory is missing.

Choices made on the way:

- **Pieces are joined.** A token then sees as few pieces as the whole context has. Without room for
  the copy they stay apart, and the text goes on.
- **Two blocks may hold a text in other pieces**, when one had room for its copy and the next one
  had not. A submission ends where the first piece of any block ends.
- **The places stay** from one text to the next, until the model is closed.

No dependency is added. The only unsafe code is three more calls from the web module to the card of
the page, and one in the program of the proofs.

## The kernels that read a batch

| Sort | Kernels | How |
| :--- | :--- | :--- |
| by place | `embedding`, `fold`, `unfold`, `norm`, `gate`, `heads`, `rates`, `pack` | the same pipeline as for one token. The second axis of the groups is the rank of a token in the batch, and is zero for one token |
| for a batch alone | `pack_bytes`, `batch_product` | the activations as signed bytes, then the product of a ternary table by eight tokens at a time, with `dot4I8Packed` |
| in the order of the tokens | `batch_convolution`, `batch_recurrence`, `batch_next` | one call that goes through the tokens, and carries the memory from one to the next |

The shaders are in `crates/tacosgpu-gpu/kernels/batch/` and their objects in `src/kernel/batch/`.
Each object of a batch holds the object of one token, and takes its constants from it. Each
computation on floats is written as in the kernel of one token, in the same order.

### What the review corrected

| Found | Corrected |
| :--- | :--- |
| The proofs took rows that fill their groups: without the guard of the convolution or of the gate, they still passed. | Rows of 200 values, where a lane too many would write in the row of the next token. |
| A projection of the length of a whole batch was accepted, and the second token read out of its row. | It is refused. |
| The names of the kernels did not begin with their entry, as the others do. | They do. |
| The test of the text that raises a fault held three pieces of it. | It holds the whole text, in both shaders. |
| The proof of `rates` drew shares that are infinite, where WGSL promises no value. | It draws no speed above zero. |

`batch_proofs`, in `src/lib.rs`, gives these objects to the judge, and goes away once a plan lays a
batch. No dependency is added, and no unsafe code.

## Reading a prompt by batches

| Part | Where | What it does |
| :--- | :--- | :--- |
| the plan | `src/plan/batch.rs`, `src/kernel/batch/follows.rs` | holds the rows of work once for each token, cuts the one of a token, lists the calls for a count of tokens |
| the submission | `src/run/`, `src/run/on_card/batch.rs` | takes the known tokens by batches, one for each submission, and writes their places at once |
| the offer of a card | `src/card/offer.rs`, `web/gpu/card.mjs`, `crates/tacosgpu-native/src/card/` | says what the language of the shaders has. Nothing more is asked of a card |
| the account | `crates/tacosgpu-web/src/account.rs` | `batch`, `batchHeldBy` and `batches` |
| the reference | `scripts/gpu_batch.py` | the plan of a batch, written apart, held by `scripts/check_gpu_records.sh` |

The paths of this table that begin with `src/` are in `crates/tacosgpu-gpu/`. `batch_proofs`, which the slice
before said would go away with the first plan of a batch, is still there.

Each part was written by one author and reviewed by another. The reviews found nothing that gives a wrong
answer. They asked for a judge of the angles of each token, for the account to be checked when the held batch
has several tokens, and for three sentences that said too much: all are corrected.
