# TacosGPU licensing

The owner selected the [MIT License](../LICENSE) on 2026-12-29.
The SPDX identifier for TacosGPU code and documentation is
[MIT](https://spdx.org/licenses/MIT.html). Include the copyright and
permission notice when distributing copies or substantial portions.
Keep the [third-party notices](../THIRD_PARTY_NOTICES) with the
materials they cover.

## Source and attribution

| Material | License | Source and scope |
|---|---|---|
| TacosGPU Rust, JavaScript, WGSL, scripts and documentation | MIT | The workspace, all five crates and the private web build packages declare MIT. |
| llama.cpp | MIT | [Pinned license](https://github.com/ggml-org/llama.cpp/blob/868803eb50d0c014f8c68a6ab94a877e90920416/LICENSE). The [character classes](../fixtures/tokenizer/README.md#classes-of-characters) and both compiled tokenizer tables derive from its Unicode table. The [reference tools](REFERENCE.md) use a separate checkout. |
| Unicode character data | Unicode-3.0 | The [Unicode notice](https://www.unicode.org/license.txt) accompanies the derived tables. |
| BitGPU | MIT | [Pinned license](https://github.com/stfurkan/bitgpu/blob/fb2d6c00a9a6800a1d92722b87af03007c59ab10/LICENSE). The [Bonsai fixtures](../fixtures/bonsai-1.7b/README.md) include sampled first-block and session values. The comparison runtime is supplied separately. |
| esbuild | MIT | [Upstream notice](https://github.com/evanw/esbuild/blob/v0.28.2/LICENSE.md). Build tool for the offline page, installed by npm. |
| Gabarito, Figtree and DM Mono | OFL-1.1 | Fonts of the [home page](WEB.md#home-page), installed by npm from Fontsource. The build copies each license beside the font files. They are not in this repository. |
| Playwright Core | Apache-2.0 | [Upstream license](https://github.com/microsoft/playwright/blob/v1.66.1/LICENSE). Drives Chrome in the home page test, installed by npm. |
| Bonsai 1.7B Q1_0 | Apache-2.0 | [PrismML GGUF repository](https://huggingface.co/prism-ml/Bonsai-1.7B-gguf/tree/210a9e99f79cb184909d49595906526eb2b3dd9a). The user supplies the weights. |
| Bonsai tokenizer and chat template | Apache-2.0 | [PrismML unpacked repository](https://huggingface.co/prism-ml/Bonsai-1.7B-unpacked/tree/a7f720bd688d7563714f3118edd97b83d06f0615). The [model guide](MODEL.md) pins the external files and revisions. |

The MIT decision covers TacosGPU's own work. The upstream terms remain
in effect for third-party code and data. For external weights, tokenizers,
templates or datasets, check the exact revision and retain the publisher's
license and applicable notices if you redistribute them. A local benchmark
does not transfer those rights to the project.

## External research inputs

The [desktop scaling report](../research/scaling/README.md) identifies
the three GGUF revisions, the BitGPU and PrismML reference engines,
and the OpenAssistant and ARC validation sources. It publishes timings,
checksums and aggregate counts. No external runtime, model, input text,
token sequences or dataset samples are bundled with that report.

## Optional hybrid lab

The [mobile experiment](../research/hybrid/README.md) includes additional
inputs. Its page names each source separately. Keep the following
distinctions when redistributing an evaluation bundle.

| Material | License | Source and scope |
|---|---|---|
| TacosGPU PTQ1_0 converter and benchmark code | MIT | Project license above. |
| Adapted BitGPU core | MIT | Same pinned runtime as above. The page embeds the upstream notice and identifies the loader modification. |
| Ternary Bonsai 2 4B and 9B, Ternary Bonsai 2.5 27B | Apache-2.0 | [Verified file identities](../research/hybrid/models.json). The GGUF files stay external. |
| OpenAssistant conversations | Apache-2.0 | [OASST1 validation data](https://huggingface.co/datasets/OpenAssistant/oasst1/tree/fdf72ae0827c1cda404aff25b6603abec9e3399b). The page includes the [license](../research/hybrid/notices/OpenAssistant.txt) for the tokenized selection. |
| ARC-Challenge questions | CC-BY-SA-4.0 | [AI2 ARC validation data](https://huggingface.co/datasets/allenai/ai2_arc/tree/210d026faf9955653af8916fad021475a3f00453). Adapted tokenized questions retain [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). |
| PrismML llama.cpp | MIT | [External CUDA reference](https://github.com/PrismML-Eng/llama.cpp/releases/tag/prism-b12397-30256a2). The page does not include that executable. |

## Distribution checklist

- Keep the root LICENSE and THIRD_PARTY_NOTICES with source distributions
  and CLI binaries. The Rust crates inherit their SPDX field from the workspace.
- The web build scripts copy both files to their output directories.
  The [single HTML page](WEB.md#open-a-single-html-file) embeds readable
  copies so it remains self-contained when distributed alone.
- Before adding a component, record its source, revision, SPDX identifier
  and where the notice travels. Keep externally downloaded weights,
  private conversations and credentials out of Git.
- Run `python3 scripts/tests/test_license.py` and the [web checks](WEB.md#build-the-offline-page)
  after a packaging change.
