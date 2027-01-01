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
