# What a batch of known tokens asks of a card

[gpu_batch.tsv](gpu_batch.tsv) is the reference of the plan of a batch: what reading several
known tokens at once asks of a card, beyond the plan of one token that
[GPU_PLAN.md](GPU_PLAN.md) describes. [gpu_batch.py](../../scripts/gpu_batch.py) computes it from
that plan of one token, with lists and numbers of the shaders copied by hand, and shares no code
with the engine. Its [test](../../scripts/tests/test_gpu_batch.py) compares with the text of the
shaders which kernels take the rank of a token, the words of a token, the packets and what each
kernel of a batch declares. The Rust planner must find the same.

```sh
python3 scripts/gpu_batch.py --batches 2,8,32 --tokens 2,7,8,9,32 --steps 32 \
  --check fixtures/hybrid/gpu_batch.tsv
python3 scripts/tests/test_gpu_batch.py
```

With `--write` in place of `--check` the first command writes the record again. A batch holds two
tokens or more, and no more than the steps of a submission: one token alone is the plan of one
token, which [gpu_plan.tsv](gpu_plan.tsv) keeps. Nothing here is a measure.

## Lines

Fields are separated by tabs. Sizes are in bytes. A model is one of the hybrids; the words `batch`
and `count` mean the most tokens that a batch holds and the tokens of one batch.

| Line | Fields |
| --- | --- |
| `settings` | the batches and the counts of tokens that the record holds, the steps of a submission, and where every card lets a bound zone start |
| `needs` | what the language of the shaders must have for a batch of more than one token |
| `host` | batch, then the zones of the buffer `batch` that the host writes before each batch: `count`, the bytes and the start of the number of tokens; `place`, the bytes of the words of a token, the start of the first zone, then how far apart they are and how many there are; and the bytes of the buffer |
| `refused` | a model and a batch that cannot be, and why. `family`: the 1.7B has no kernel that reads a batch. `alignment`: a row of which a token has its part would put the second token where a card may not bind it; the rows and their bytes follow |
| `kernel` | model, name, entry of its shader, then its lanes, the group memory and the storage bindings it uses, and its constants. `BATCH=batch` is the most tokens of a batch |
| `slices` | model, then each row of which the queries, keys and attention bind the part of one token, with the bytes of that part |
| `binds` | model, part of the work, then what each call is given, `kernel=binding:buffer,…`. A run between brackets is made for each token in turn: `buffer@t` is the part of the token of rank `t`, which starts at `t` times its bytes, and `batch:place@t` its words |
| `calls` | model, count of tokens, part of the work, then its calls in order, as `kernel@groups`. `8x7` is 8 groups along one axis and 7 along the other. A run between brackets is made for each token in turn, and the number after it says how many times |
| `grows` | model, batch, the bytes that a batch adds to those of one token, then each row that grows and its bytes |
| `limits` | model, batch, then the largest buffer but the keys and values, and the largest count of groups on one axis, of lanes, of group memory and of bindings: the most that one token or any batch asks |

The parts of a batch are those of a token: `start`, then `recurrent` or `attention` and
`feed_forward` for each block, then `end`, which stands in place of `choice` and `no_choice`: a
batch reads tokens that are all known, and computes no score. The part `pieces` of `binds` stands in
place of the attention of each token when the text holds several pieces: `score` and `mix` once for
each piece that holds a token, `share` once. The three run on the groups of `attention`, one group
for each head. All the tokens of a batch go into the same piece, so the run of each token is the
same.

## How a batch changes the calls of one token

| Calls of one token | In a batch of `count` tokens |
| --- | --- |
| `embedding`, `unfold`, `norm`, `fold`, `gate`, `heads`, `rates` | the same kernel, on `groups x count`: the second axis is the rank of the token |
| `pack:<width>` | `pack_bytes:<width>`, on the same axes: signed bytes in place of planes of bits |
| `product:<columns>x<rows>`, `+` when it adds | `batch_product:<columns>x<rows>`, once. A unit of work is a packet of 8 tokens against one row, and a group does 8 of them: `rows × ⌈count / 8⌉ / 8` groups, rounded up |
| `convolution`, `recurrence`, `next` | `batch_convolution`, `batch_recurrence`, `batch_next`, once, on the groups of one token |
| `queries`, `keys`, attention | the same kernel, once for each token, on its rows and its words |

A row of a block holds one row for each token, and so grows with the batch: `hidden`, `normed`,
`turned`, `packed`, `projected`, `gates`, `up`, `convolved`, `rates`, `reads`, `mixed`, `query`,
`key` and `value`. The scores and their shortlist, the shares of the attention, the turns of the
positions and the memories do not.

No batch of the record passes a limit that every card gives: at most 31,040 groups on an axis of
65,535, 256 lanes of 256, 16,384 bytes of group memory of 16,384 and 6 bindings of 8. Only a table
of weights asks for a larger buffer than every card gives, and one token asks for it too. So no
line refuses a batch for a limit.
