# The format of the KV cache · implementation · 2027-01-01

For the [scope](01-scope.md). The tests of each commit were written before its code. The commits are
named by their titles: they are moved once onto `main` before their pull request.

## First slice: the setting and 16 bits

| Commit | What it brings |
| --- | --- |
| round a number of the KV cache to 16 bits | One number, in whole numbers. Every word of 16 bits and the limits are held to the binary16 of Python, in [fixtures/kv](../../../fixtures/kv/README.md) |
| let the attention read keys and values through one interface | The attention of both families asks the cache for two things: a score for each token, and a weighted sum of the values. The 32-bit cache answers with the loops that it had |
| keep the KV cache of a session in 16 bits | A dense or a hybrid session in a room that the caller lends |
| count the KV cache in its format | The plan of both families |
| choose the format of the KV cache with `kv-format` | The setting, the default of the command line, a request that gives it, and the refusals of a graphics card and of the web module |

The pages of 4 and of 2 bits came after, in the [second slice](#second-slice-pages-of-4-and-of-2-bits).

## Choices

- A sum is carried in 64 bits and rounded once, as everywhere in the core, whatever the format.
- A token is computed on a desk of 32-bit floats, then rounded into the cache. It reads its own keys and
  values rounded, as the next tokens will: the Python reference does the same.
- Two numbers share a word of 32 bits, as a buffer of a graphics card holds them.
- The core names no default. The one of the command line stands in its default configuration.

## What the other parts of the engine must know

- `kv-format` is required by the table of the settings: a request on any path must give it. The web module
  takes it on a card and on its processor, which keeps `f32` alone.
- The hosted checks do not run `python3 scripts/kv_oracle.py --check fixtures/kv` yet.

## Second slice: pages of 4 and of 2 bits

| Commit | What it brings |
| --- | --- |
| name the levels of a 4-bit and of a 2-bit code | The sizes that a code can name, from a Python reference |
| read numbers of a few bits out of words in one place | One reader for 16, 4 and 2 bits |
| close a page of keys or values in 4 or in 2 bits, and read it | 128 rows of a head coded once, then read without being decoded |
| let the caller of a mirrored block keep its rows | The Python reference of a whole text |
| count a KV cache in pages of 4 or of 2 bits | The plan, for each pinned file and its whole context |
| hold a session's keys and values in pages of 4 or of 2 bits | A dense or a hybrid text that closes its pages as it goes |
| mix a head without a file, for the formats h4 and h2 | Signs and Walsh-Hadamard, with the transform that the hybrid models already use |
| take h4 and h2 from `--kv-format` | The setting, its help and the plan of the command |

What `h4` and `m4` do not share is one thing, where the mix of a head comes from
([mixes.rs](../../../crates/tacosgpu-core/src/kv/mixes.rs)). The page, its code and its reading are the same.

## Third slice: pages on a graphics card

| Part | What it brings |
| --- | --- |
| [keeping](../../../crates/tacosgpu-gpu/src/hybrid/keeping/mod.rs) | How a block of attention keeps its keys and values is one object: `Exact` for floats, `Paged` for pages. The attention no longer knows which |
| [places.rs](../../../crates/tacosgpu-gpu/src/plan/places.rs) | The plan counts keys and values by steps of places: one, 32 or a page |
| [closing.rs](../../../crates/tacosgpu-gpu/src/plan/closing.rs) | A list of calls of its own closes a page, after the token or the batch that fills it |
| [kernel/paged](../../../crates/tacosgpu-gpu/src/kernel/paged/mod.rs) | One object for each computation, and [their shaders](../../../crates/tacosgpu-gpu/kernels/paged/closed.wgsl): keep a token, note the closed pages and the open one, gather, close |
| [judge/pages](../../../crates/tacosgpu-gpu/tests/support/judge/pages/mod.rs) | The proof of N16: pages, notes and takings held to the processor, then the tokens chosen |

A card rounds some ties of the 8-bit products the other way. The proof gives the processor the rows that the card
computed, then compares what both make of them.
