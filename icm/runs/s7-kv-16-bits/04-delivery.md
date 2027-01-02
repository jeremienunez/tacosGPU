# The format of the KV cache, delivered

Branch `feature/tg-015-kv-16-bits` starts from `main` after the program for a graphics card. Its pull request
targets `main`. The [scope](01-scope.md), the [implementation](02-implementation.md) and the
[validation](03-validation.md) follow. The [guide of the command](../../../docs/CLI.md#settings), the table of the
scenarios, the backlog and the changelog say the same.

For a person who types a command, nothing changes but one more option: `--kv-format f16` keeps the keys and values
in half the bytes, on the processor. A caller of the web module must now name the format, and has `f32` alone.

Three things to know before a use:

- eight tokens agree on four files, which says nothing of a long answer: the trial of 16 bits, K1 and K2, is not run;
- a graphics card refuses `f16`, by the name of the setting;
- no speed was measured.

The merge is the owner's.

Next task: pages of 4 and of 2 bits, on the word of the owner.

## Second slice · 2027-01-02

On `feature/tg-015-kv-pages`, delivered with [the drawer of the page](../s7-site-hybrids/01-scope.md#the-thought-in-a-drawer)
in pull request 106. `--kv-format h4` keeps the keys and values in 4 bits and `h2` in 2, on the processor, for every
admitted file. The default stays `f32`. A graphics card and the web module refuse both by the name of the setting.

## Third slice · 2027-01-02

On `feature/tg-015-kv-card`, delivered with [the chat in 4 bits](../s7-site-hybrids/01-scope.md#the-cache-of-a-hybrid-in-4-bits)
and the 27B on a computer, in one pull request from `feature/tg-013-site-h4`. A graphics card keeps the keys and values of a
hybrid file in `h4` or `h2`. The page asks for `h4`, and the native program for what `--kv-format` says: `f32` by default.
The 1.7B keeps `f32` on a card.

Next task: the 9B in `h4` on a phone, once it is online.
