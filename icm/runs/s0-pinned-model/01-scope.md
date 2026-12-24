# TG-002 — pinned real model and its directory (G01)

## Requirements and baseline

S0 in the [PO](../../../docs/PO.md), section "Modèles de référence": before
integration, lock the URL and revision of the model, the SHA-256 of the GGUF
and of the tokenizer, the exact quantization format, the dimensions, the
template and the redistribution rights. Contributes to US-03 with a real
file. Scenario [G01](../../../features/roadmap.feature).

Baseline `b95dacd`, `main` after pull request 1, [green CI](https://github.com/jeremienunez/tacosGPU/actions/runs/51456720767).
The [reader](../../../crates/tacosgpu-core/src/gguf/) of TG-001 is validated on
synthetic files. A directory-only read of the first 7 MiB of the real file
agreed with the offsets of the research lab; that was informative, not G01.

## Inputs

- [Reader contract](../../../docs/GGUF.md), [q1.rs](../../../crates/tacosgpu-core/src/q1.rs),
  [tests/gguf.rs](../../../crates/tacosgpu-core/tests/gguf.rs), [BDD matrix](../../../docs/BDD.md),
  [engineering rules](../../_shared/engineering.md), [layout rule](../../../CONTRIBUTING.md).
- [probe.sh](../../../research/edge/probe.sh), which already pins the GGUF
  for the lab, and its [sources](../../../research/edge/SOURCES.md).
- Public artifacts, read on 2026-12-23 from the Hugging Face API:
  - `prism-ml/Bonsai-1.7B-gguf` at `210a9e99f79cb184909d49595906526eb2b3dd9a`,
    file `Bonsai-1.7B-Q1_0.gguf`, 248,302,272 bytes, SHA-256
    `3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3`,
    licence tag `apache-2.0`.
  - `prism-ml/Bonsai-1.7B-unpacked` at `a7f720bd688d7563714f3118edd97b83d06f0615`:
    `tokenizer.json`, 11,422,654 bytes, SHA-256
    `aeb13307a71acd8fe81861d94ad54ab689df773318809eed3cbe794b4492dae4`, and
    `chat_template.jinja`, 4,063 bytes.
- Reference reader: `gguf-py` 0.19.0 of llama.cpp at
  `868803eb50d0c014f8c68a6ab94a877e90920416`, the revision already pinned for
  the format. It lists `Q1_0` as type 41 with blocks of 128 weights in 18 bytes.

## Scope

One vertical slice: the real pinned file goes through `Gguf::parse` and every
figure of its directory is compared with a reference produced by other code.

1. Write the pins in one document: model, tokenizer, template, quantization
   format, dimensions, licence as published, reference reader.
2. A script fetches the pinned files into a directory outside the repository
   and refuses them unless size and SHA-256 match.
3. A reference script reads the file with `gguf-py` and NumPy, without any
   code of this repository, and writes a small text manifest: header figures,
   every metadata pair, every tensor with name, type, shape, position and
   size. For each Q1_0 tensor it adds the number of blocks, a checksum of the
   scales and a checksum of the first decoded row. It also checks that the
   vocabulary and the template stored in the GGUF are those of the pinned
   tokenizer files. The manifest is committed; the script can rebuild it and
   compare.
4. A Rust test for G01 reads the whole file once, parses it, and compares
   everything with the manifest. It checks that each payload is a view into
   the bytes of the file, not a copy. The test needs the file, so it is
   ignored by default and fails, not passes, when asked to run without it.
5. A CI workflow fetches the files, rebuilds the manifest with the reference
   reader, compares it with the committed one and runs the G01 test on x86-64
   and on native ARM64.

## Expected tests

| Given | When | Then |
|---|---|---|
| The pinned GGUF, size and SHA-256 verified | `Gguf::parse` reads the whole file | 32 metadata pairs, 310 tensors, alignment 32, data offset 5,945,120, tensor bytes 242,357,152, required length 248,302,272 |
| The reference manifest | Each tensor is looked up by name | Same type, shape, position and size as the reference, for the 113 F32 and 197 Q1_0 tensors |
| Each Q1_0 tensor | Its scales are read and its first row decoded by `Q1Matrix` | Same block count and same checksums as the NumPy reference |
| Each metadata pair | Read by key | Same type and value, or same length and checksum for strings and arrays |
| The pinned `tokenizer.json` and `chat_template.jinja` | The reference script compares them with the GGUF | Same 151,669 tokens in the same order, same template |
| Every tensor payload | Its address range is compared with the file buffer | Inside the buffer: no second copy of the file is held |
| The G01 test asked to run without the file | `cargo test -- --ignored` | Failure with a message that names the variable to set |
| A manifest line altered | The G01 test runs | Failure that names the tensor or the key |

## Out of scope and dependencies

- Choice of the project licence: the owner's decision. This slice records the
  licence published with the weights and does not redistribute them.
- Tokenizer implementation, model configuration, inference, golden prompts,
  tokens and logits, memory accounting of a session: TG-004 to TG-006.
- Running the reference runtime to generate text, and device or browser
  baselines: they need hardware and stay in TG-002's other boxes.
- Comparison with the 3.4 GB float weights of the unpacked repository.
- No weight, prompt or credential enters Git. The manifest holds names,
  shapes, positions and checksums only.
- New code respects the 200-line limit; the test file is the allowed exception.

## Acceptance

- The pins are written once and the fetch script enforces them.
- The committed manifest is reproduced by the reference reader in CI.
- The G01 test passes on x86-64 and native ARM64 against that manifest, and
  fails on an altered manifest and without the file.
- Registry, oracle, ICM and layout checks pass; the default test run reports
  G01 as ignored, not as passed.
- The status records say what G01 covers and what stays open in TG-002.
