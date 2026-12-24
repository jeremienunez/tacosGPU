# TG-002 validation — pinned model and G01

## Local run, 2026-12-23

Revision: working tree on `cf3328f`, branch `feature/tg-002-pinned-model`.
Machine: Linux 6.12 x86-64 virtual machine, two cores at low priority.
Tools: rustc and cargo 1.95.0, toolchain 1.81.0 for the minimum version,
Node.js 26.15.1, Python 3.12.16 with NumPy 2.3.5 and `gguf` 0.19.0 installed
from llama.cpp at `868803eb50d0c014f8c68a6ab94a877e90920416`.

| Command | Result |
|---|---|
| `python3 scripts/check_bdd.py` | 27 mapped Rust tests, 12 future scenarios, 39 total |
| `python3 scripts/check_oracle.py` | three sections passed |
| `python3 scripts/check_layout.py` | 44 code files within 200 lines |
| `python3 scripts/tests/test_layout.py` | exit 0 |
| `cargo test --workspace --locked --offline` | 1 + 17 + 9 tests and the doctest passed; `bdd_g01` reported as ignored |
| `cargo +1.81.0 test --workspace --locked --offline` | same |
| `cargo clippy --workspace --all-targets --locked --offline` | no warning |
| `cargo build --workspace --release --locked --offline` | built |
| benchmark smoke, binary and ternary | `"equal":true` twice |
| `cargo check --locked --offline -p tacosgpu-core --target wasm32-unknown-unknown` | passed |
| `cargo test --locked --offline -p tacosgpu-core --target wasm32-wasip1` under Node.js | 17 + 9 tests and the doctest passed; `bdd_g01` reported as ignored |
| `rustfmt --check --edition 2021 crates/tacosgpu-core/tests/model.rs` | clean |
| `bash scripts/fetch_pinned_model.sh <directory>` | three files, size and SHA-256 `OK` |
| `python3 scripts/model_reference.py <directory> --check fixtures/bonsai-1.7b/reference_directory.tsv` | "Reference manifest reproduced: 348 lines identical." |
| `cargo test --release --locked --offline -p tacosgpu-core --test model -- --ignored`, variable unset | failed as required: "set TACOSGPU_BONSAI_GGUF to the pinned Bonsai-1.7B-Q1_0.gguf" |
| the same with `TACOSGPU_BONSAI_GGUF` set to the pinned file | `bdd_g01` passed |

## G01 on the real file

- File: 248,302,272 bytes, SHA-256
  `3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3`.
- Read by `Gguf::parse` with the default limits: 32 pairs, 310 tensors
  (197 Q1_0 and 113 F32), alignment 32, data offset 5,945,120, tensor bytes
  242,357,152, required length 248,302,272.
- The 344 lines rebuilt by the Rust test equal the manifest of the reference
  reader: every pair, every tensor, every payload checksum, and for each Q1_0
  tensor the block count, the scales and the first decoded row.
- Tokenizer: the reference script found the 151,669 tokens, the 151,387
  merges and the 4,063-byte template stored in the GGUF equal to the pinned
  `tokenizer.json` and `chat_template.jinja`.
- Memory: the test binary peaked at 245,240 KiB of resident memory for a file
  of 242,483 KiB, measured with `/usr/bin/time -v`. One run took 1.4 s in
  release.

## Checks that the test can fail

- Seven alterations of the manifest inside the test (a position, a value, a
  shape, the token count, a payload checksum, a scales checksum, a first-row
  checksum): each is refused with the name of the tensor or key.
- A manifest shortened by one tensor: "344 lines read, 343 in the manifest".
  A file length wrong by one byte: refused.
- During development, holding a second copy of the file in the test made the
  memory assertion fail at 487,948 KiB. The copy was then removed.
- The fetch scripts refused a directory inside the repository with exit code
  2 and created nothing. The reader script refused a non-empty directory with
  exit code 2 and left its content in place.

## First attempt: what had not run

The local attempt above could not pass the gate. At that point nothing had
run on native ARM64, and neither the workflow "Real model import" nor the
usual CI had run for the branch, which was not on GitHub. The gate said so
with `fail:`; its text is kept in the [gate record](03-validation.check.md).

## CI runs, 2026-12-23

The branch was published and proposed as [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5).

| Commit | Workflow | Run | Result |
|---|---|---|---|
| `13b67c0` | Real model import | [51462764724](https://github.com/jeremienunez/tacosGPU/actions/runs/51462764724) | passed on x86-64 and native ARM64 |
| `13b67c0` | Core correctness | [51462764590](https://github.com/jeremienunez/tacosGPU/actions/runs/51462764590), push [51462708502](https://github.com/jeremienunez/tacosGPU/actions/runs/51462708502) | four jobs passed |
| `c5e5e0e` | Real model import | [51463093674](https://github.com/jeremienunez/tacosGPU/actions/runs/51463093674) | passed on x86-64 and native ARM64 |
| `c5e5e0e` | Core correctness | [51463093506](https://github.com/jeremienunez/tacosGPU/actions/runs/51463093506), push [51463085773](https://github.com/jeremienunez/tacosGPU/actions/runs/51463085773) | four jobs passed |

Read in the logs of both "Real model import" runs, on each runner
([x86-64](https://github.com/jeremienunez/tacosGPU/actions/runs/51463093674/job/159033127314), [ARM64](https://github.com/jeremienunez/tacosGPU/actions/runs/51463093674/job/159033126805)):

- the three pinned files downloaded and reported `OK` by size and SHA-256;
- "Reference manifest reproduced: 348 lines identical." by `gguf-py` and
  NumPy 2.3.5 on Python 3.12.16;
- G01 asked to run without the file: `bdd_g01 ... FAILED` with "set
  TACOSGPU_BONSAI_GGUF to the pinned Bonsai-1.7B-Q1_0.gguf", which the step requires;
- G01 on the pinned file: `bdd_g01 ... ok`, about 0.7 s, with rustc 1.100.1.
  The Linux memory bound is part of that test and held on both runners.

"Core correctness" on both commits: registry with 27 mapped tests, oracle,
ICM and layout checks, 26 tests and the doctest on x86-64 and native ARM64
with `bdd_g01` reported as ignored, release build, benchmark smoke, WASM32
compilation, and the same 26 tests as WASM32 under Node.js.

`c5e5e0e` only moves the workflow from `actions/setup-python@v5` to `v7`:
the first run passed with a warning that `v5` targets a Node.js version the
runners no longer provide. The second run has no such warning.

## Still not run

- G01 as WASM32: the test is ignored there. The WASI test program receives
  no directory, so it cannot be given a 248 MB file.
- Systems other than Linux: the memory bound is skipped there.
- No peak-memory figure was recorded in CI; the 245,240 KiB above is local.
- Nothing beyond the directory: no tokenizer, no inference, no device.

## Review fixes, `2042d98` to `573ef40`

Correction of [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5), proposed as [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6).

**Failure first.** On the scripts of `a580162`, locally: all 10 cases of
`test_fetch_pinned_model.py` failed (the previous file was replaced, or a
partial file was left) and all 7 altered folders of
`test_fetch_reference_reader.py` were accepted with exit code 0. In CI,
[run 51466800636](https://github.com/jeremienunez/tacosGPU/actions/runs/51466800636) failed at `0c72ba9` on x86-64 and native
ARM64 with `(('interrupted', True, 18, ''), 'previous file changed')`. That
run stopped at the first test: the failure of the second test before its fix
is local evidence only.

**After the fixes**, at `573ef40`:

| Check | Result |
|---|---|
| `python3 scripts/tests/test_fetch_pinned_model.py` | 10 of 10, locally and in [run 51467807753](https://github.com/jeremienunez/tacosGPU/actions/runs/51467807753) on x86-64 and native ARM64 |
| `python3 scripts/tests/test_fetch_reference_reader.py` | clean reuse accepted, 7 of 7 altered folders refused untouched, same run, both runners |
| "Core correctness" | [51467807753](https://github.com/jeremienunez/tacosGPU/actions/runs/51467807753), push [51467753226](https://github.com/jeremienunez/tacosGPU/actions/runs/51467753226): four jobs passed |
| "Real model import" | [51467807791](https://github.com/jeremienunez/tacosGPU/actions/runs/51467807791): passed on x86-64 and native ARM64 |

Read in the logs of "Real model import" on each runner: the three files
downloaded by the corrected script and reported `OK`; on the second fetch,
with a `curl` that refuses to download, the three files reported "OK, already
there"; the reference reader accepted again after the real `pip install`;
"Reference manifest reproduced: 348 lines identical."; `bdd_g01` failing
without the file and passing on it.

Local checks on Linux x86-64:

- Each fix weakened three ways makes its test fail: no cleanup, download to
  the final path, no SHA-256 check; no comparison of changes, Git error
  ignored, optional locks allowed (the index is then rewritten).
- The reviewer's two cases on a copy of a real checkout at `868803eb`: an
  edited `gguf-py/pyproject.toml` is refused with ` M gguf-py/pyproject.toml`
  and the edit is still there; a deleted one is refused and not restored.
- A real download of `chat_template.jinja` over a wrong file replaced it,
  with the usual permissions and no leftover.
- Reference script on the real file, peak resident memory by stage: after
  `GGUFReader` 538 MiB before and after the change; after hashing 774 MiB
  before, 538 MiB after; at the end about 800 MiB in both cases. The hashing
  copy is gone. The final peak does not move: the index that `gguf-py` builds
  for the 151,669 tokens and merges takes 538 MiB, and reading every tensor
  through the memory map counts its 242 MB of pages as resident.

Not run: a process killed outright (SIGKILL), which cannot clean up; the
fetch scripts on a system other than Linux.

## Second round: a directory in the place of a file, `daaa0e4` to `7b34c42`

**Failure first.** On the script of `fdb9e3a`, with stand-in pins: the four
"directory in the way" cases and the "directory appears during the download"
case failed, 5 of 5. By hand, the script ended with exit code 0 and the
directory then held `.Bonsai-1.7B-Q1_0.gguf.partial.5I7fvc` beside the
user's own file. In CI, "Core correctness" failed at `daaa0e4` on x86-64 and
native ARM64, runs [51469193717](https://github.com/jeremienunez/tacosGPU/actions/runs/51469193717) and [51469184906](https://github.com/jeremienunez/tacosGPU/actions/runs/51469184906), on the
assertion that the script must not end with exit code 0.

**After the fix**, at `7b34c42`:

| Check | Result |
|---|---|
| `python3 scripts/tests/test_fetch_pinned_model.py` | 10 earlier cases, the successful download and the 5 directory cases pass, locally and in [run 51469380794](https://github.com/jeremienunez/tacosGPU/actions/runs/51469380794) on x86-64 and native ARM64 |
| "Core correctness" | [51469380794](https://github.com/jeremienunez/tacosGPU/actions/runs/51469380794), push [51469373152](https://github.com/jeremienunez/tacosGPU/actions/runs/51469373152): four jobs passed |
| "Real model import" | [51469380856](https://github.com/jeremienunez/tacosGPU/actions/runs/51469380856): real download, reuse without download, manifest reproduced and G01 on x86-64 and native ARM64 |

Local checks on Linux x86-64:

- Removing the check before the downloads, the `-T` option or the handling of
  links makes the test fail each time. Without the check, `mv -T` still
  refuses the directory, but only after a download; without `-T`, a directory
  that appears during the download receives the file; without the link
  handling, the link is replaced by the file.
- On the real files: the three pinned files are reused; a real download of
  `chat_template.jinja` replaces a wrong file; a directory named
  `chat_template.jinja` is refused with exit code 2 and still holds only its
  own file.

Not covered: a place taken by something that is neither a file nor a
directory, such as a device or a named pipe.

## After the merge of the correction, 2026-12-24

[Pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6) was merged into the feature branch as `5066c04`. Its tree is
the one of `1804bb4`, the head that the runs above validated. The validations
of [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5) then ran again on `5066c04`, on Linux x86-64 and native ARM64:

- "Core correctness" [51472656516](https://github.com/jeremienunez/tacosGPU/actions/runs/51472656516), and [51472647965](https://github.com/jeremienunez/tacosGPU/actions/runs/51472647965) for the push: passed.
- "Real model import" [51472656537](https://github.com/jeremienunez/tacosGPU/actions/runs/51472656537): passed. The logs show the two fetch
  tests, the pinned files reported `OK, already there` by the second fetch,
  `Reference manifest reproduced: 348 lines identical.`, G01 failing without
  the file and passing on it, on both runners.

Pull request 5 was merged into `main` as `eb73e04` after these runs. On
`main`: "Core correctness" [51472958985](https://github.com/jeremienunez/tacosGPU/actions/runs/51472958985) and "Real model import"
[51472959046](https://github.com/jeremienunez/tacosGPU/actions/runs/51472959046) passed on both runners.
