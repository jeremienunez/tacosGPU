# What the web module takes from the model file

Run on 2027-01-01 on the desk computer, Linux x86-64, Rust 1.100.1, Node 24.15.0, Chrome
159.0.8154.112 and its NVIDIA RTX 5070 Ti Laptop card. `44b9157` is the last commit that changes
the program and the web module, `b579748` the last that changes the home page. Each check ran on
the commit that it is about, or after it. This is no bench: no speed is recorded.

| Call or file | Before | After |
| :--- | :--- | :--- |
| no `backend` | `auto` | refused, names `backend` |
| a graphics card without `precision` | `int8` | refused, names `precision` |
| no `context` | refused | the length that the file declares |
| no `maxNewTokens` | refused | to the end of the text or of the context |
| a quota past the room | refused | taken; `stop` says `context` when the context ends first |
| a file of 513 places, or whose longest token has 513 bytes | refused | read, by the command line and by the module |

With the 1.7B file, which declares 32,768 tokens, the module still refuses its own context on both
paths, with the reason. The processor of a browser holds 9,359 tokens: that context is created,
9,360 is refused. The kernels of a graphics card hold 512.

| Check | Result |
| :--- | :--- |
| `cargo test --workspace --locked --offline`, Rust 1.100.1 and 1.81.0 | 229 pass, 38 ignored |
| 194 commands recorded before this slice, every setting given | same code, output and diagnostic, byte for byte |
| the 1.7B file: `dense_reads`, `file_bound`, `allocation`, `dense_unchanged`, `pinned`, the web suites | pass |
| the 2B, 4B, 9B and 27B files: the 8 tokens of the reference | 8 of 8 for each |
| the module under Node and in Chrome, with SIMD, scalar, without JSPI and offline | pass |
| contexts of 32, 512 and 1,024 tokens in Chrome: where the text ends, and its tokens beside those of the command line | the same |
| the graphics card, `int8` and `f32`: the recorded tokens, no quota, one past the room, a prompt of 511 to 513 tokens | pass |
| the standalone page on the graphics card, then on the processor | pass |
| the home page under Node | 59 of 59 pass |
| the home page in Chrome, with the real file, on the processor: every scenario of its browser test but W107 | pass |
| W107 of the same test on the graphics card: 436 tokens, more than three minutes on the processor | pass |
| on the processor, an answer of 208 tokens; on the card, twelve questions in a row, two answers cut by the context | pass |
| 24 faults planted one at a time in a copy | each fails a test |

A prompt that leaves one place, on the card as on the processor: the token that fills it is given,
and the next one is only compared with the end of the text. A prompt that fills the context whole
gets no token and says `context`, or `eos` when the model ends there.
