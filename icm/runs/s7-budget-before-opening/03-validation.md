# What the command reads, before and after

Run on 2026-12-31 on the desk computer, Linux x86-64, Rust 1.100.1, at `3354311`. Opens and bytes
are counted by `strace` on the pinned file.

| Command | Before | After |
| :--- | :--- | :--- |
| a plan or a generation, a budget from 1 to 248,302,272 | 1 open, 5,945,120 bytes | nothing |
| a plan, without a budget or with one that holds the file | 2 opens, 11,890,240 bytes | 1 open, 5,945,120 bytes |
| a generation with an admitted budget | 3 opens, 260,192,512 bytes | 2 opens, 254,247,392 bytes |
| five threads, a missing quota, a setting of the hybrid files | 1 open, 5,945,120 bytes | nothing |

104 commands were compared with the code of before: 100 give the same bytes and the same code.
The four others join a context longer than the file to a second fault, as the
[implementation](02-implementation.md) says.

| Check | Result |
| :--- | :--- |
| `cargo test --workspace --locked --offline` | 204 pass, 34 ignored |
| `cargo fmt --all --check`, both linters of the hosted workflow | pass |
| the tests of `tacosgpu-cli` with Rust 1.81.0 | pass |
| on the pinned file: `dense_reads`, `file_bound`, `pinned`, `dense_unchanged` (L15, L18), `allocation` | pass |
| the six Python checks of the repository, `git diff --check` | pass |

Not run here: ARM64, which the hosted checks run; a phone; the hybrid files, whose code does not
change.
