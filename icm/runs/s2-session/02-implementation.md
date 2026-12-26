# TG-005 implementation — the tokens of a text through every block

Branch `feature/tg-005-session`, cut from `main` at `fbc3634`.

## Changed

- [session/](../../../crates/tacosgpu-core/src/session/), a new folder of the core: `cache.rs` (`ModelConfiguration::cache_len`,
  `KvCache`), `advance.rs` (`ModelWeights::advance`) and the `mod.rs` that says what
  each holds. 203 lines, the longest file 115.
- [lib.rs](../../../crates/tacosgpu-core/src/lib.rs) declares the folder, gives `KvCache`, and has one refusal more:
  `Error::ContextFull { context }`. No dependency, no `unsafe`, no allocation; the core
  stays `no_std`. The reader, the operators, the positions, the attention, the
  configuration, the weights, the block and the tokenizer are unchanged.
- Two scripts, each with its test:
  - [model_session.py](../../../scripts/model_session.py) chains the Python second writing of a block for two texts on
    the small model and writes [small_session.tsv](../../../fixtures/session/small_session.tsv), 27 lines; [test_model_session.py](../../../scripts/tests/test_model_session.py);
  - [session_reference.py](../../../scripts/session_reference.py) reads two files of BitGPU and writes [all_blocks.tsv](../../../fixtures/bonsai-1.7b/all_blocks.tsv), 16
    lines; [test_session_reference.py](../../../scripts/tests/test_session_reference.py).
- The pages of the two records: [fixtures/session/README.md](../../../fixtures/session/README.md), new, and a section of
  [fixtures/bonsai-1.7b/README.md](../../../fixtures/bonsai-1.7b/README.md).
- [session.feature](../../../features/session.feature), seven scenarios, each one Rust test of the same name:
  [tests/session.rs](../../../crates/tacosgpu-core/tests/session.rs) (S02 to S06), [tests/session_allocation.rs](../../../crates/tacosgpu-core/tests/session_allocation.rs) (S07),
  [tests/model_session.rs](../../../crates/tacosgpu-core/tests/model_session.rs) (S08, on the real file), and [support/session_record.rs](../../../crates/tacosgpu-core/tests/support/session_record.rs),
  which reads the record of the small model.
- The workflows:
  - [ci.yml](../../../.github/workflows/ci.yml): the record of the small model found again and the two script tests, on
    both Linux runners. S02 to S07 run with the other tests of the core: on both
    runners, with Rust 1.81 and as WASM, with each table of the classes of characters.
  - [model.yml](../../../.github/workflows/model.yml): one file more fetched from BitGPU at the pinned revision; the record
    of the scores rebuilt from it; the test of that script on the fetched files; S08
    required to fail without the model file, then S08. Four paths more in each list:
    the folder of the cache, the test, the script and its test.
- A new page, [SESSION.md](../../../docs/SESSION.md), and what the earlier pages say of the chain and of the
  cache: the [README](../../../README.md), the [context map](../../../CONTEXT.md), [DEVELOPMENT.md](../../../docs/DEVELOPMENT.md), [BLOCK.md](../../../docs/BLOCK.md), [MEMORY.md](../../../docs/MEMORY.md).

## Design

- **The length of the row is the context.** `KvCache::new` takes a configuration and a
  row, and nothing else: a caller cannot state one context and lend the row of
  another. `cache_len` gives the length for a context before anything is lent.
- **One formula for the count.** `cache_len` is `kv_cache_bytes` of the memory plan in
  32-bit values, divided by four. The refusals are those of the plan, and the figure
  of the plan and the row of a cache cannot drift apart.
- **One row for the keys and the values.** The first half holds the keys and the second
  half the values; in each half, block after block; in a block, token after token. A
  block gets the rows of the tokens held and of one more, the last being the place of
  the token that comes: the rows that `BlockWeights::advance` already takes.
- **The cache holds the row.** It borrows it for as long as it lives. `keys` and
  `values` give rows to read; only `advance` adds a token.
- **The position is the count of tokens held.** A caller cannot give a position that
  the cache contradicts.
- **A full cache refuses**, with one new refusal that carries the context. Nothing
  slides, as the owner's study asks of every limit of capacity.
- **Refusals in one order, and nothing written before the fourth.** Lengths, then a
  full cache, then the token, then the computation. The working row is checked for the
  tokens held and one more, and for the context when the cache is full: a caller that
  lends the row of the context is told that the cache is full.
- **A token counts when its last block is done.** The count of tokens moves once, after
  the loop of the blocks. A token that a block refuses has written its place in the
  blocks before; that place is past what the cache shows, and the next token writes
  over it.
- **A cache knows two sizes of its model**: the number of blocks and the length of a
  key. They are what a wrong cache would break: with another number of blocks or
  another length of key, a row of an accepted length would be cut at wrong places.
- **Expected values of the small model from the mirrors of the block.** The script
  writes no arithmetic of its own: it gives each step the rows that a cache would
  give. It refuses a record where two results that must differ are equal.
- **Expected values of the real file from another engine**, as for the first block:
  one score in 1,024, the five highest with their tokens, and the size of the row. The
  order of the five highest is recorded only when it is decided: the script refuses
  two neighbours closer than 1/1024 among the six highest, and its test holds a pair
  exactly that far apart, which is taken.

## Against the scope

- **The sentence of the scope on the working row was wrong, and was made exact before
  the first push.** It asked for the row of the tokens held and one more, always. A
  full cache would then have answered that the row of the context is short. The scope
  now says: never for more tokens than the context.
- **Five scenarios hold more than the scope listed.**
  - S02: the working row of the tokens held and one more is enough at each token. The
    tests first lent the row of the context everywhere, and a chain that always asked
    for the row of the context would have passed.
  - S03: the bytes of the three other rows of a text of the pinned model at context
    512, because the page states them.
  - S04: a state one value short or long, against a full cache. Before a cache that is
    not full, the lookup of the token refuses such a state with the same refusal: only
    a full cache shows that the chain looks at the length itself.
  - S05: two caches that were cut for a model one size apart from the small one, one
    block or keys of 64 values, each in a row of a length that the small model accepts.
    The cache of the pinned model alone did not tell the two sizes apart.
  - S07: the weights are read and the cache is cut under the counter too, and a fifth
    token is refused by the full cache.
- **The distance of a size in S08 is 0.002**, fixed after the first run, which measured
  0.00049. The last token alone is more than a thousand times further for a score and
  for a size.
- **Three refusals are written and reached by no test**: the page lists them.

## Found while writing

- Gains of the largest finite value before the attention of the second block give what
  S05 needs: a token that the second block refuses after the first has written. The
  scope named it as a risk.
- The script of the real file first sorted the 151,669 scores of each token to find six
  of them. It now keeps the six highest only.

## Not done here

- The three other requests of the owner's study: the template that writes the markers,
  the parts of a text joined before the cut, a long piece never cut. They are in the
  [TODO](../../../TODO.md) as requirements of the next slice.
- The memory plan does not add the rows of a text.
- No comparison with the reference runtime of llama.cpp.

## Commands

```sh
python3 scripts/model_session.py --check fixtures/session/small_session.tsv
python3 scripts/tests/test_model_session.py
python3 scripts/tests/test_session_reference.py
cargo test --locked --offline -p tacosgpu-core --test session --test session_allocation
TACOSGPU_BONSAI_GGUF=/path/to/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_session -- --ignored
```
