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

The two other slices, pages of 4 and of 2 bits, are not in this pull request. They wait for the word of
the owner.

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
