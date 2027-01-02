# What each model asks of a card

[gpu_plan.tsv](gpu_plan.tsv) is the reference of the execution plan: for each pinned model, and
for the two small models of the tests, every buffer, every kernel with its constants, the
calls of one token and the limits to ask of the card.
[gpu_plan.py](../../scripts/gpu_plan.py) computes it from the configuration records alone and
shares no code with the engine. The Rust planner must find the same.

```sh
python3 scripts/gpu_plan.py --contexts 512,1024,2048,4096,8192 --steps 8 --lanes 16 --check fixtures/hybrid/gpu_plan.tsv
python3 scripts/tests/test_gpu_plan.py
```

With `--write` in place of `--check` the first command writes the record again. To the
contexts given it adds the one that each file declares. Nothing here is a measure.

## Lines

Fields are separated by tabs. Sizes are in bytes, floats are the eight hexadecimal digits
of their 32 bits. One **place** is what one token keeps in one block. A **zone** is the part of
a buffer that holds one row, when several rows share that buffer.

| Line | Fields |
| --- | --- |
| `settings` | what the record was written with; `guaranteed` is the binding that the WebGPU standard promises on every card |
| `buffer` | model, name, then the part it belongs to, how many there are and the bytes of one. The part `sent` is written by the host before each submission |
| `zones` | model, name of a shared buffer, the context when its rows follow it, then each row with its bytes, in the order of the buffer. A row that every block has is named once, without its block. Only the 1.7B has such buffers |
| `kernel` | model, name, then its lanes, the group memory and the storage bindings it uses, and its constants. `CONTEXT=context` is the context opened |
| `calls` | model, part of the work, then its calls in order, as `kernel@groups`. `256x6` is 256 groups along one axis and 6 along the other |
| `binds` | model, part of the work, then for each of its calls, in the same order, what the kernel is given: `kernel=binding:buffer,…`. A zone comes after the name of its buffer: `arena:hidden`. `kv` is a piece of the keys and values of the block |
| `limits` | model, then the largest buffer but the keys and values, and the largest count of groups on one axis, of lanes, of group memory and of bindings |
| `place` | model, then the bytes of one place, the blocks that keep it, the places that the layout keeps together, and `piece`: the places that one buffer holds at most, so that it fits a binding of `guaranteed` bytes, or of the largest table when that is more. A context longer than that takes several pieces in each block |
| `pages` | model, `h4` or `h2`, then the places of a page, its bytes in one block, and `fixed` and `whole` as in `context`, at the context that the file declares. The 1.7B has no pages |
| `context` | model, context, then the buffers that follow it, `fixed`: everything but the keys and values, and `whole`: with the keys and values of the whole context |

A token runs the part `start`, then its blocks, then `choice`, or `no_choice` when the next token
is known. A block of a hybrid is `recurrent` or `attention`, then `feed_forward`. A block of the
1.7B is `block`. The part `pieces` stands in place of `attention` when the text holds several
pieces: `score` and `mix` once for each piece that holds a token, `share` once.

## What the buffers hold

| Name | What it holds |
| --- | --- |
| `…:signs`, `…:scales` | the two buffers of a ternary table, which bears the name of its tensor |
| `qkv`, `out`, `gateUp`, `down`, `head` | the binary tables of the 1.7B, one buffer each, signs first, then scales. In order: the queries, keys and values of a block; the output of its attention; the two halves of its feed-forward layer; the way back; the tokens, which also give the scores |
| `rotation:<width>` | the signs that turn the rows of this width |
| `turns` | cosines and sines of positions, from the table of the core: those of one submission for a hybrid, those of the whole context for the 1.7B |
| `tokens` | four words, the tokens of the context, then the one chosen from the last place: a stop token there ends the answer, any other says that the context is full. The four words are the place of the token, a fault, the place where its piece of keys and values ends, and the place where the submission starts |
| `shares` | for each head, one share for each place of the context; then the sum of each head, and the place that each one has reached among the pieces |
| `gains` | the gains of every norm of the 1.7B, block after block |
| `arena` | the rows of a text of the 1.7B, `tokens` and `shares` among them |

A zone starts at a multiple of 256 bytes, where every card lets a binding start. The bytes left
before it are counted, and no kernel reads them. The arena ends at a multiple of 65,536 bytes.

## Names of the kernels

The names are those of the work, not of a model nor of the shaders that came before.

| Here | Prototype | Here | Prototype |
| --- | --- | --- | --- |
| `embedding` | embedding | `heads` | gated rms |
| `unfold`, `fold` | inverse, rotate | `gate` | swiglu |
| `norm` | rms | `queries`, `keys` | queries, append keys |
| `pack:<width>` | int8 | `attention` | attention |
| `product:<columns>x<rows>`, `+` when it adds | ternary | `score`, `share`, `mix` | none: attention over several pieces |
| `rates`, `convolution`, `recurrence` | decay, causal, delta | `shortlist`, `winner`, `next` | shortlist, winner, position |

So one name can be two kernels, by the model of the line. The 1.7B shares `norm`, `shortlist`,
`winner` and `next` with the hybrids, and has other kernels where its file differs:
[binary](../../crates/tacosgpu-gpu/src/kernel/binary/mod.rs), for tables that hold one sign for
each weight, and [striped](../../crates/tacosgpu-gpu/src/kernel/striped/mod.rs), for keys laid by
stripes of 32 places.

| On a line of the 1.7B | Kernel | Shader of the page today |
| --- | --- | --- |
| `embedding` | binary | embed |
| `pack` under `int8`, `sums` under `float`; a list of calls writes `pack` for both | binary | quantize, prepareF32 |
| `product:<columns>x<rows>`, `+` when it adds, `:gated` when its first half opens the second | binary | product |
| `positions` | striped | rotate |
| `attention`; `score`, `share`, `mix` | striped | attention; none |
| `norm` | shared | attNorm, ffnNorm |
| `shortlist`, `winner`, `next` | shared | shortlist, choose, advance |
