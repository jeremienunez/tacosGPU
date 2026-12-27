# Record of two texts through the small model

`small_session.tsv` says what the [small model](../configuration/README.md) must give when the tokens of two
texts go through its two blocks, one token after the other, and how many values a cache
of keys and values holds for a context. It is a small text file, written by
[model_session.py](../../scripts/model_session.py). The script shares no code with the engine. The
[page of the cache](../../docs/SESSION.md) explains what is compared.

This folder holds no weight. The file of the small model is the one of the
[record of the weights](../weights/README.md): the script and the Rust tests each build it, and the `file`
line here is the `file` line there.

## Lines of the record

Fields are separated by tabs. Lines that start with `#` are comments.

| First field | Then |
|---|---|
| `file` | the length of the file of the small model in bytes, and the fingerprint of all its bytes |
| `cache` | a context, and how many values the row of a cache holds for it |
| `text` | the name of a text, and its tokens |
| `step` | one token through one block: the text, the place of the token in it, the block, the token, and the fingerprints of its state after the block, of its key and of its value |
| `scores` | the text, the place of a token in it, the token, and its five output scores, word for word |

A fingerprint is 64 bits over the 32-bit words of the values, in order, as in the
[fixture of the operators](../operators/README.md).

## The count of a cache

In each block, one token keeps one key and one value per head of keys: 2 heads of 64
values in the small model, so 128 values of keys and 128 of values, in each of the 2
blocks. That is 512 values per token. The three contexts of the record are one token,
three tokens, and the context that the small model was trained for, 4,096.

The script refuses a context of zero or past the trained one, as the engine does.

## The two texts

| Name | Tokens | Why |
|---|---|---|
| `a` | 4, 0, 2, 0 | four tokens; token 0 comes twice, at the places 1 and 3 |
| `b` | 1, 3, 1 | three tokens, none of them in `a`; token 1 comes twice, at the places 0 and 2 |

The position of a token is its place in its text: 0, 1, 2 and so on. Each token starts
from its row of the table of tokens and goes through block 0, then block 1. In a
block, it sees the tokens of its text that came before it: the keys and the values
that this block made for them. The scores of a token are computed from its state
after the last block.

The first token of `a` is the first token of the [record of the block](../block/README.md), at the same
position and seeing nothing: its two `step` lines and its `scores` line hold the same
words in both records, and the [test of the script](../../scripts/tests/test_model_session.py) compares them.

The script refuses to write a record where two results that must differ hold the same
values:

- every state is another row, and every key is another row;
- a value is the row of another value in one case only: in block 0, for the same
  token. There, the value of a token does not depend on its position nor on what it
  sees. Token 0 has the same value at the places 1 and 3 of `a`, and token 1 at the
  places 0 and 2 of `b`. In block 1 they differ.

A step that showed a token none of the tokens before it would give the same state to
a token at its two places: the [test of the script](../../scripts/tests/test_model_session.py) gives it such a step, and no
record is written.

## Who reads the record

- The script itself, with `--check`: it builds the file again and compares. Each step is
  the Python second writing of a block and goes through the exact check of the
  [record of the block](../block/README.md); what this script adds is which rows go to which step. It takes
  about two and a half minutes on one core.
- The Rust tests of scenarios S02 to S06, [tests/session.rs](../../crates/tacosgpu-core/tests/session.rs), and of S07,
  [tests/session_allocation.rs](../../crates/tacosgpu-core/tests/session_allocation.rs): they build the file, read its weights with the crate,
  and must find the lines. The engine gives the state of a token after the last block
  only: the fingerprint of a state after block 0 is read by the script alone.

Do not edit the record by hand. Write it again with `--write`, or compare it with `--check`:

```sh
python3 scripts/model_session.py --check fixtures/session/small_session.tsv
```

The script takes no manifest: it computes on the small model only, as the
[script of the block](../block/README.md#who-reads-the-record) does.

## Greedy continuation

[greedy.tsv](greedy.tsv) records six decisions computed by
[generation_scores.py](../../scripts/generation_scores.py). Each tab-separated
row holds the session, zero-based step, first winning ID, and the five
comma-separated F32 words in hexadecimal. The script replays fixed histories
through the independent small-model computation, checking each proposed ID
against the previous scores. Session A ends at the quota, session B at EOS 1.
Run `python3 scripts/generation_scores.py --check` from the root.
