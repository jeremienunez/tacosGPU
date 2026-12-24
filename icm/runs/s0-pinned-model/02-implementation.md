# TG-002 implementation — pinned model and G01

Branch `feature/tg-002-pinned-model`, cut from `main` at `b95dacd`.

## Changed

- [Model page](../../../docs/MODEL.md): the pins in one place. Model, tokenizer
  and template with revision, size and SHA-256; quantization format;
  dimensions read from the file; reference reader; licence as published.
- [fetch_pinned_model.sh](../../../scripts/fetch_pinned_model.sh): downloads the
  three pinned files into a directory outside the repository and refuses a file
  whose size or SHA-256 differs. A file already present and correct is kept.
- [fetch_reference_reader.sh](../../../scripts/fetch_reference_reader.sh):
  fetches only the `gguf-py` folder of llama.cpp at the pinned revision.
- [model_reference.py](../../../scripts/model_reference.py): reads the file
  with `gguf-py` and NumPy, with no code of this repository. `--write` builds
  the manifest and `--check` compares it with the committed one.
- [reference_directory.tsv](../../../fixtures/bonsai-1.7b/reference_directory.tsv),
  348 lines and 33,873 bytes, with its [description](../../../fixtures/bonsai-1.7b/README.md).
  It holds names, shapes, positions and checksums, no weights.
- [tests/model.rs](../../../crates/tacosgpu-core/tests/model.rs): test `bdd_g01`
  for [G01](../../../features/model.feature). The scenario left the
  [roadmap file](../../../features/roadmap.feature) with the same ID.
- [model.yml](../../../.github/workflows/model.yml): workflow "Real model
  import" on Linux x86-64 and native ARM64.
- Status documents: README, context map, BDD matrix, reader contract,
  development notes, TODO and changelog.

The Rust library is unchanged: no file under `crates/tacosgpu-core/src/` or
`crates/tacosgpu-bench/` differs from `main`.

## Design

- **Reference from another project.** The manifest is written by the reader
  of llama.cpp, at the revision already pinned for the format in TG-001. The
  Rust test never calls it: it rebuilds the same lines with `Gguf` and
  `Q1Matrix` and compares text. A disagreement names the line.
- **What a line holds.** Numbers and booleans in full. A float as the
  hexadecimal form of its stored bits, so that no rounding hides a difference.
  A string as length and CRC-32. An array as element type, count, stored size
  and CRC-32. A tensor as name, type, shape, absolute position, size and
  CRC-32 of the payload.
- **Scales.** For each Q1_0 tensor the reference adds the number of blocks,
  the CRC-32 of the two scale bytes of every block, and the CRC-32 of the
  first row decoded by NumPy to little-endian F32. The Rust side decodes that
  row with `Q1Matrix::decode_row`. The two decoders share nothing.
- **Tokenizer with a known hash.** The fetch script pins `tokenizer.json` and
  `chat_template.jinja` by SHA-256. The reference script refuses to write the
  manifest unless the 151,669 tokens in order, the 151,387 merges and the
  template stored in the GGUF equal those files.
- **No second copy of the file.** The test reads the file once into a buffer.
  It checks that each payload starts inside that buffer at the position the
  directory gives. On Linux it also reads the peak memory of the process and
  requires less than 1.25 times the file size.
- **A test that cannot pass by accident.** `bdd_g01` is `#[ignore]`: a default
  run reports it as ignored. Asked to run without the variable
  `TACOSGPU_BONSAI_GGUF`, it fails with a message that names the variable. It
  also alters its own copy of the manifest seven times and requires each
  refusal to name the culprit, then checks a shorter manifest and a wrong file
  length.
- **Index size.** The test first calls `Gguf::parse` with an empty index,
  reads `IndexTooSmall { required }` and allocates exactly that. It then
  repeats the read with `parse_directory` on the directory prefix alone and
  requires the same figures, with `DataOutOfBounds` for an absent payload.
- **Workflow cost.** The 248 MB download runs only when the reader, `q1.rs`,
  the test, the manifest, the scripts or the workflow change, and on manual
  request. The usual CI stays as it was.
- **Explicit refusals in the scripts.** The reference script stops with a
  message through its own `require`, not `assert`, which Python can compile
  away. The two fetch scripts refuse a path inside the repository before they
  create anything, and the reader script never deletes an existing directory.

## Deviations and decisions open to the owner

- The scope names a "reference"; the choice of `gguf-py`, a reader and not a
  runtime build, is recorded in the scope gate and on the model page.
- The Rust test does not hash `tokenizer.json`: the core has no SHA-256 and no
  JSON reader, and adding either for a test would be scope drift. The hash is
  enforced by the fetch script and the equality by the reference script.
- CRC-32 detects differences; it is not a defence against tampering. The
  SHA-256 of the whole file, checked at download, plays that role.
- `rustfmt` is applied to the new test file only, as in TG-001.

## Review follow-up

The owner's [review of pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5#issuecomment-8013363525) at `a580162` asked for four
changes. They are made on `correction/tg-002-pinned-model/pr-5`, cut from the
feature at `a580162` and proposed as [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6).

1. **A failed download replaced the previous file** (`4a36762`).
   [fetch_pinned_model.sh](../../../scripts/fetch_pinned_model.sh) wrote
   straight to the final path. It now downloads to a unique temporary file in
   the same directory, verifies size and SHA-256 there, then renames it onto
   the target in one step. A trap removes the temporary file on failure,
   SIGHUP, SIGINT and SIGTERM. Fix `093eaba`.
2. **A cached reference reader was not verified** (`4a36762`).
   [fetch_reference_reader.sh](../../../scripts/fetch_reference_reader.sh)
   accepted any directory whose HEAD was the pinned revision. It now requires
   the package files and a `gguf-py` tree without staged, unstaged or
   untracked changes, stops on a Git error, reads without writing and never
   changes what it finds. Fix `3ce11d6`.
3. **Whole-file read and tensor copies** (`6d754f3`).
   [model_reference.py](../../../scripts/model_reference.py) hashes the file
   with `hashlib.file_digest` on an open stream and checksums each contiguous
   tensor through a byte view of the memory map. Commit `7e62d76`.
4. **Python minimum** (`6d754f3`, `13b67c0`). The script and the model page
   said 3.10; NumPy 2.3.5 and `hashlib.file_digest` need 3.11. Both now say
   3.11 and the script stops with a message on an older Python. Commit `c09beac`.

Regression tests were written first, in `2042d98`, and wired into CI by `0c72ba9`:

- [test_fetch_pinned_model.py](../../../scripts/tests/test_fetch_pinned_model.py):
  a stand-in `curl`, no network. Four bad transfers (interrupted, refused,
  error page, right size with wrong bytes), each with and without a previous
  file, then a transfer stopped by SIGINT and by SIGTERM.
- [test_fetch_reference_reader.py](../../../scripts/tests/test_fetch_reference_reader.py):
  a local stand-in repository. The script is copied with only its two pins
  changed, so the pins cannot be overridden in normal use. A clean folder is
  reused twice; seven altered folders must be refused and left as found.

Also added: the [workflow](../../../.github/workflows/model.yml) runs both
fetch scripts a second time after the real download and the real `pip
install` (`cd562c7`), and the [model page](../../../docs/MODEL.md) says how
the scripts treat what is already there (`573ef40`).

Second round of the same review, 2026-12-24, on the download fix itself
(`093eaba`): when a directory, or a link to one, sat where a pinned file is
expected, the script downloaded anyway, moved the temporary file inside that
directory and reported `OK`. The owner asked for a refusal before the
download, for `mv -fT --` and for two regression tests.

- [fetch_pinned_model.sh](../../../scripts/fetch_pinned_model.sh) checks every
  destination before the first download starts and refuses a directory or a
  link to a directory with exit code 2, leaving it as it was. The final
  rename is `mv -fT --`: the target is the file itself, never a directory to
  move into. Fix `24ac718`. The three pinned files are now listed once, in
  `each_pinned_file`, so that the check and the download walk the same list.
- [test_fetch_pinned_model.py](../../../scripts/tests/test_fetch_pinned_model.py),
  `daaa0e4`, before the fix: a directory and a link to a directory, each in
  the place of the first and of the last pinned file. Each case checks the
  refusal, that no download started, that nothing is left in the folder and
  that the directory keeps its content. A fifth case covers a directory that
  appears during the download, which only `-T` stops. These cases need a
  download that would succeed: they run a copy of the script whose pinned
  sizes and SHA-256 are those of three small stand-in files. A sixth case
  checks that such a download is accepted.

Not done: a process killed outright cannot clean up, so a hidden `.partial`
file can remain beside the target, which itself is never partial. The reuse
check relies on Git's comparison and does not examine files Git ignores.

## Known limitations

- Only the first row of each Q1_0 tensor is decoded to numbers on both sides.
  The other rows are compared as bytes through the payload checksum.
- The memory bound is checked on Linux only. Other systems keep the
  address-range check.
- The workflow has not run: it needs the branch on GitHub. ARM64 evidence for
  G01 does not exist yet.

## Validation commands

```sh
python3 scripts/check_bdd.py
python3 scripts/check_layout.py
git diff --check
bash scripts/fetch_pinned_model.sh /path/outside/bonsai
bash scripts/fetch_reference_reader.sh /path/outside/llama
python3 -m pip install numpy==2.3.5 /path/outside/llama/gguf-py
python3 scripts/model_reference.py /path/outside/bonsai --check fixtures/bonsai-1.7b/reference_directory.tsv
cargo test --release --locked --offline -p tacosgpu-core --test model -- --ignored   # must fail
TACOSGPU_BONSAI_GGUF=/path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model -- --ignored
```
