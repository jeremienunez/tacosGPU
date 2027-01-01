# What the command line takes from the model file

Run on 2027-01-01 on the desk computer, Linux x86-64, 24 threads, Rust 1.100.1. `0879923` is the
last commit that changes the program. Every check below ran on it or after it.

| Command | Before | After |
| :--- | :--- | :--- |
| the 1.7B file without `--context` | refused, code 2 | the 32,768 tokens of the file |
| a hybrid file without `--context` | refused, code 2 | the 262,144 tokens of the file |
| no `--max-new-tokens` | refused, code 2 | to the end of the text or of that context |
| a hybrid file without `--threads` | 4 threads | the 24 of this machine |
| a context that a 32-bit machine cannot count | `invalid session layout` or `memory plan overflow` | names `--context` |

The most memory that the process took. In each row, both contexts give the same tokens:

| File | Tokens | At 64 tokens | At the length of the file |
| :--- | ---: | ---: | ---: |
| 1.7B, before | 1 | 260 MiB | not run; 2,038 MiB at 8,192 |
| 1.7B | 4 | 250 MiB | 252 MiB |
| 2B | 4 | 447 MiB | 449 MiB |
| 4B | 2 | 976 MiB | 977 MiB |
| 9B | 2 | 1,976 MiB | 1,976 MiB |
| 27B | 1 | 5,887 MiB | 5,887 MiB |

With neither setting, the 2B file answers a question in 58 tokens and stops at the end of its text.

194 commands recorded on the program of before, all with a context and a quota, were compared.
142 give the same bytes. 32 differ only in lines of the trace, which say `absent` or `config`
in place of `default`. 20 are plans of a hybrid file without `--threads`: they count 24 threads
in place of 4, and give the bytes of before with `--threads 4`.

| Check | Result |
| :--- | :--- |
| `cargo test --workspace --locked --offline`, also with Rust 1.81.0 | 218 pass, 38 ignored |
| formatting, both linters, the release and WebAssembly builds, the size limits, the suites under WASI | pass |
| on the 1.7B file: `dense_reads`, `file_bound`, `allocation`, `dense_unchanged`, `pinned`, the web suites | pass |
| on the 2B, 4B, 9B and 27B files: the 8 tokens of the reference | 8 of 8 for each |
| the Python checks of the repository, `git diff --check`, the tests of the page | pass |
| 15 faults planted one at a time in a copy | 14 fail a test or the build; the other changes nothing with this compiler |

Not run here: ARM64 and the other hosted checks; a phone; the speed of a hybrid file on every
thread; a text that fills a long context, which is for a graphics card.
