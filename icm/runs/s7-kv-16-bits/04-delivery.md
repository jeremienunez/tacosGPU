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
