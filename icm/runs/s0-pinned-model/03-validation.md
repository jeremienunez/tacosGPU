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

## Not run

- **Native ARM64.** No run of G01, of the fetch scripts or of the reference
  script on ARM64.
- **The workflow "Real model import".** It has never run: the branch is not
  on GitHub. Whether `actions/setup-python` and the `pip` installation behave
  on the ARM runner is unknown.
- **The usual CI** for this branch, for the same reason.
- G01 as WASM32: the test is ignored there. A 248 MB file is not given to the
  WASI test program, which receives no directory.
- Other systems than Linux: the memory bound is skipped there.

## Evidence still to attach

Links to the two "Real model import" jobs and to the "Core correctness" run
for the published branch. Until then G01 is not marked passed in the
[BDD matrix](../../../docs/BDD.md) and stays unticked in [TODO](../../../TODO.md).
