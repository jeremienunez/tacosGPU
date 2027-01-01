# What each model asks of a card

[gpu_plan.tsv](gpu_plan.tsv) is the reference of the execution plan: for each pinned model, and
for the two small models of the tests, every buffer, every kernel with its constants, the
calls of one token, the limits to ask of the card, and how the keys and values grow with
the text. [gpu_plan.py](../../scripts/gpu_plan.py) computes it from the configuration
records alone and shares no code with the engine. The Rust planner must find the same.

```sh
python3 scripts/gpu_plan.py --contexts 512,1024,2048,4096,8192 --steps 8 --lanes 16 --prompt 15 --check fixtures/hybrid/gpu_plan.tsv
python3 scripts/tests/test_gpu_plan.py
```

With `--write` in place of `--check` the first command writes the record again. To the
contexts given it adds the one that each file declares. Nothing here is a measure.

## Lines

Fields are separated by tabs. Sizes are in bytes, floats are the eight hexadecimal digits
of their 32 bits. One **place** is what one token keeps in one block.

| Line | Fields |
| --- | --- |
| `settings` | what the record was written with; `guaranteed` is the binding that the WebGPU standard promises on every card |
| `buffer` | model, name, then the part it belongs to, how many there are and the bytes of one. Ternary tables have two: `:signs` and `:scales`. `rotation:<width>` holds the signs of a width. The part `sent` is written by the host before each submission: `turns` holds the cosines and sines of its positions, from the table of the core |
| `kernel` | model, name, then its lanes, the group memory and the storage bindings it uses, and its constants. `CONTEXT=context` is the context opened, `INTEGER=activation` is 1 under `int8` and 0 under `float` |
| `calls` | model, part of the work, then its calls in order, as `kernel@groups`. A token runs `start`, the part of each block by its kind, then `choice` or `no_choice` |
| `binds` | model, part of the work, then for each of its calls, in the same order, what the kernel is given: `kernel=binding:buffer,…`. `kv` is a piece of the keys and values of the block. The part `pieces` is what stands in place of `attention` when the text holds several pieces: `score` and `mix` once for each piece that holds a token, `share` once |
| `limits` | model, then the largest buffer but the keys and values, and the largest count of groups on one axis, of lanes, of group memory and of bindings |
| `place` | model, then the bytes of one place, the blocks that keep it, the places that the layout keeps together, and the places of the largest piece |
| `context` | model, context, then the buffers that follow it (`tokens` of a hybrid holds four words, the context, then the token chosen from the last place: a stop token there ends the answer, any other says that the context is full), `fixed`: everything but the keys and values, and `whole`: with the keys and values of the whole context |
| `growth` | model, then the binding asked, the places held, those copied to get there, the pieces of one block, the total held and the most held on the way. A text of `prompt` tokens that fills the context of its file |
| `asks` | the same on a card with room for `room` bytes: what came of each step, and every ask in order, as `block:pieces`, with `!` when the card refused |

## Names of the kernels

The names are those of the work, not of the shaders that came before.

| Here | Prototype | Here | Prototype |
| --- | --- | --- | --- |
| `embedding` | embedding | `heads` | gated rms |
| `unfold`, `fold` | inverse, rotate | `gate` | swiglu |
| `norm` | rms | `queries`, `keys` | queries, append keys |
| `pack:<width>` | int8 | `attention` | attention |
| `product:<columns>x<rows>`, `+` when it adds | ternary | `score`, `share`, `mix` | none: attention over several pieces |
| `rates`, `convolution`, `recurrence` | decay, causal, delta | `shortlist`, `winner`, `next` | shortlist, winner, position |

The 1.7B keeps the entry names of its own shaders. Its `pack` is `quantize` or
`prepareF32`, by the rule of activations.

## How the keys and values grow

They are a list of pieces, one buffer each, never larger than the binding asked: the
largest table of the model, or what the standard guarantees when that is more. Two steps
follow when the text reaches the places held.

1. **Room.** As many places again in every block, never past the context. All the blocks
   or none: on a refusal what was just created is given back and half is asked, down to
   the step of the layout. Refused there, the card is full.
2. **Order.** Block after block, the last two pieces become one when they fit in one:
   create, copy, destroy both. A refusal leaves them as they are: the kernels take any
   list. Never more than one block is held twice.

So a text takes one piece in each block as long as it fits in one, a budget equal to
`whole` is enough to the byte, and a card that is nearly full is used to the last place.
