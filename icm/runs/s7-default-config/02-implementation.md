# Who answers for a setting that nobody gives

The tests came first. `6114c81` holds the scenarios of the node: 12 tests of the command line
and 2 of the core fail on the code of before, and 5 more on the pinned 1.7B file (its message
says eleven for the first count). `698a2ee`, `650b2dd`, `4f0eb4b` and `9e03f49` were also seen
failing before their code.

| Where | What changes |
| :--- | :--- |
| core, `settings/` | The table says what holds for a setting that is not given: the file for the context, the context for the generation, nothing for the activation rule and its group, which a hybrid file requires (`Limits::hybrid`). It holds no value. |
| `default.settings`, `defaults.rs` | The two lines of the default configuration. They are given to a request that leaves them out, after the command and before the model file. |
| `dense.rs`, `hybrid/mod.rs` | The settings are resolved on the one read of the directory. The command on the 1.7B file has its own file (`3f3bc73`, a move). |
| `trace.rs` | Each line says who answered: `given`, `config`, `file`, `context`, `default` or `absent`. |
| `lib.rs`, `input.rs`, `request.rs`, `hybrid/` | The room of a context is asked for, given back, then taken as zeros that nobody writes. A refusal names `--context`. |
| `scripts/planted_defaults.py` | A default written beside the name of a setting fails the check, which lists the 16 places that stand, each with its reason: 12 wait for the slices of the web module, the card, the site and the standalone page, and 4 are no default. Its header says what it does not see. |

Choices made on the way:

- **Memory before the context of the file.** The plan had the other order. A test asks for a
  context that no machine holds: with the row that the code of before writes whole, it took the
  desk computer into its swap once. The memory changed first, and that test now runs in a
  process that is granted 4 GB.
- **Two requests for a row, under one lock.** `Vec::try_reserve_exact` answers with an error but
  gives no row; `vec![0; n]` gives a row that nobody writes but stops the process when there is
  no room. Without the lock, two requests at once in one process could still stop it: the
  review found it, and `refused_context.rs` holds it.
- **One reason for a context that is too long**, whether the machine has not its room or cannot
  count it, as on 32 bits.
- **A hybrid file takes every thread of the machine.** It took four at most, a number that came
  from the 1.7B file and stood in no configuration. The tokens are the same at every count
  (L10). No measurement says which count is the fastest.
- **A switch that nobody gives is `absent off`** in the trace: it has no default.

A Rust caller sees three changes. `Limits` has one more field, `hybrid`. `Standing::Count` and
`Standing::Choice`, which held values, are gone. On a hybrid file, a request that does not give
the activation rule and its group is refused by their name.
