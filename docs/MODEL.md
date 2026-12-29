# Pinned reference model

The first real model of the project is Bonsai 1.7B in the Q1_0 format. This
page fixes which files are meant, how to fetch them, and what the tests check
on them. The files stay outside Git: the repository holds their fingerprints
and a small text [manifest](../fixtures/bonsai-1.7b/README.md), never the weights.

The CLI and browser worker use this Q1_0 model. The [PTQ1_0 research
files](../research/scaling/README.md#files-and-memory) have different
layouts and hybrid state. Their checksums identify experimental inputs,
outside the standard loader's supported configuration.

All figures below were read on 2026-12-23 from the publisher's API and from
the downloaded files.

## Pinned files

| File | Published in | Revision | Bytes | SHA-256 |
|---|---|---|---|---|
| `Bonsai-1.7B-Q1_0.gguf` | [prism-ml/Bonsai-1.7B-gguf](https://huggingface.co/prism-ml/Bonsai-1.7B-gguf/tree/210a9e99f79cb184909d49595906526eb2b3dd9a) | `210a9e99f79cb184909d49595906526eb2b3dd9a` | 248,302,272 | `3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3` |
| `tokenizer.json` | [prism-ml/Bonsai-1.7B-unpacked](https://huggingface.co/prism-ml/Bonsai-1.7B-unpacked/tree/a7f720bd688d7563714f3118edd97b83d06f0615) | `a7f720bd688d7563714f3118edd97b83d06f0615` | 11,422,654 | `aeb13307a71acd8fe81861d94ad54ab689df773318809eed3cbe794b4492dae4` |
| `chat_template.jinja` | same repository | same revision | 4,063 | `30a75d10e60b57e2f260420163dd59720dacf9f63b9a8de070d65dd80a7b30f7` |

[fetch_pinned_model.sh](../scripts/fetch_pinned_model.sh) holds the same
values and refuses a file whose size or SHA-256 differs. A download is
written beside its target and takes its place only once size and SHA-256
match. If it fails or is interrupted, the file that was there before stays
as it was.
A directory, or a link to one, found in the place of one of these files
is refused before any download and left alone.

## Reference reader

The reference is the GGUF reader of another project: `gguf-py` 0.19.0 from
[llama.cpp](https://github.com/ggml-org/llama.cpp/tree/868803eb50d0c014f8c68a6ab94a877e90920416/gguf-py)
at revision `868803eb50d0c014f8c68a6ab94a877e90920416`, with NumPy 2.3.5 and
Python 3.11 or later, the minimum that this NumPy accepts. That revision lists `Q1_0` as tensor type 41, with
blocks of 128 weights in 18 bytes.

[fetch_reference_reader.sh](../scripts/fetch_reference_reader.sh) fetches it.
A directory fetched earlier is reused only if it is at that revision with
`gguf-py` unmodified: an edited, deleted, added or staged file stops the
script, which changes nothing and leaves the repair to you. So does a file of
`gguf-py` that Git was told to leave out of its comparisons
(`assume-unchanged`, `skip-worktree`), because an edit behind such a mark
would not show.

It is a reader, not a runtime: it does not generate text. The runtime of
llama.cpp, at the same revision, is run separately to obtain reference tokens
and logits: see the [reference run](REFERENCE.md).

## What the file contains

| Property | Value |
|---|---|
| Container | GGUF version 3, little-endian, alignment 32 |
| Metadata pairs | 32 |
| Tensors | 310: 197 in Q1_0 and 113 in F32 |
| Start of tensor data | byte 5,945,120 |
| Tensor bytes | 242,357,152 |
| Quantization | Q1_0, GGML type 41, `general.file_type` 40, quantization version 2 |
| Architecture | `qwen3`, 28 blocks |
| Embedding and feed-forward widths | 2,048 and 6,144 |
| Attention | 16 heads, 8 key-value heads, key and value length 128 |
| Context length | 32,768 |
| Position encoding | RoPE, frequency base 1,000,000; YaRN scaling factor 4, original context 8,192 |
| RMS normalization epsilon | 1e-6 |
| Tokenizer | model `gpt2`, pre-tokenizer `qwen2`, 151,669 tokens, 151,387 merges |
| Special tokens | end of sequence 151,645, padding 151,643, no beginning-of-sequence token added |
| Chat template | 4,063 bytes, identical to `chat_template.jinja` |
| Sampling defaults stored in the file | top-k 20, top-p 0.85, min-p 0, temperature 0.5 |

How many bytes these figures lead to, item by item and for a chosen context,
is on the [memory page](MEMORY.md).

## Fetch and check

Choose a directory outside the repository. The model takes 248 MB.

```sh
bash scripts/fetch_pinned_model.sh /path/outside/bonsai
TACOSGPU_BONSAI_GGUF=/path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model -- --ignored
```

To rebuild the reference manifest with the reference reader and compare it
with the committed one:

```sh
bash scripts/fetch_reference_reader.sh /path/outside/llama
python3 -m pip install numpy==2.3.5 /path/outside/llama/gguf-py
python3 scripts/model_reference.py /path/outside/bonsai \
  --check fixtures/bonsai-1.7b/reference_directory.tsv
```

The [Real model import](../.github/workflows/model.yml) workflow runs these
steps on Linux x86-64 and native ARM64. It starts only when the reader, the
test, the manifest or these scripts change, so that the 248 MB download does
not happen on every push. [First runs](https://github.com/jeremienunez/tacosGPU/actions/runs/51463093674) passed on both.

## What scenario G01 checks

[G01](../features/model.feature) is executed by [tests/model.rs](../crates/tacosgpu-core/tests/model.rs).

- The whole file goes through `Gguf::parse` with the default limits.
- Header figures, the 32 metadata pairs and the 310 tensors are compared, line
  by line, with the manifest written by the reference reader: type and value
  of each pair, and name, type, shape, position and size of each tensor.
- Every payload is checksummed. For each Q1_0 tensor the scales are
  checksummed and the first row is decoded by `Q1Matrix`, then compared with
  the same row decoded by NumPy.
- Each payload is a view into the bytes of the file. On Linux the test also
  checks that peak memory stays under 1.25 times the file size, so no second
  copy of the file exists.
- A manifest with one altered value is refused with the name of the tensor or
  key at fault.

The reference script, not the Rust test, checks that the vocabulary, the
merges and the chat template stored in the GGUF are those of the pinned
`tokenizer.json` and `chat_template.jinja`.

The test needs the model file, so a default `cargo test` reports it as
ignored, not as passed. Asked to run without the file, it fails.

## What G01 does not check

- No text is encoded or decoded by G01. The [tokenizer](TOKENIZER.md) came later, with a
  scenario of its own on this file, D08.
- No inference, no logits, no generated token.
- Only the first row of each Q1_0 tensor is decoded as numbers; the rest of
  each payload is compared by checksum.
- G01 checks the file. Device measurements and comparisons against
  [reference tokens](REFERENCE.md) and [full score rows](LOGITS.md)
  are separate tests.

## Licence as published

TacosGPU's own code and documentation use the [MIT License](../LICENSE).
The two pinned PrismML repositories publish their weights, tokenizer and
chat template under Apache-2.0. Each provides its own LICENSE and NOTICE.txt.
The download scripts retrieve the external files from the publisher.
See the [licensing inventory](LICENSING.md) for the source revisions
and the notices covering the reference tools and data.
