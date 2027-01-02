# TacosGPU — executable backlog

Last reviewed: 2026-12-29. Priority is an end-to-end reference model on low-end ARM,
then measured optimizations and browser/mobile portability. The [PO](docs/PO.md)
owns requirements; the [BDD matrix](docs/BDD.md) owns acceptance status.
Completed boxes mean evidence exists, not that the whole sprint is delivered.

## Current work

The [weighted MVP status](docs/ROADMAP_STATUS.md) uses the marked checklist items below.
Tags are invisible in GitHub Markdown; keep them when checking or editing a tracked item.

<p align="center">
  <a href="#web-mvp">
    <picture>
      <source media="(max-width: 600px)" srcset="https://raw.githubusercontent.com/jeremienunez/tacosGPU/automation/roadmap-status/docs/assets/readme/progress-mobile.svg">
      <img src="https://raw.githubusercontent.com/jeremienunez/tacosGPU/automation/roadmap-status/docs/assets/readme/progress.svg" alt="Weighted progress and estimated time to the S6 web MVP. View the roadmap." width="100%">
    </picture>
  </a>
</p>

**Current scope.** The default CLI and browser support the pinned
Bonsai 1.7B Q1_0. See the [device matrix](docs/DEVICES.md) for native,
WASM and WebGPU evidence. The [full score check](icm/runs/s2-logits/03-validation.md#native-linux-checks)
covers Linux x86-64 and ARM64. The automatic bar counts completed
deliverables through S6. An experiment can advance a task without
satisfying its final acceptance criteria.

| Work | Evidence in hand | Next check |
| :--- | :--- | :--- |
| TG-002 · Memory and devices | [Separate KV accounting](docs/MEMORY.md#nfr-03-and-the-kv-cache) and [OnePlus baseline](research/baseline/README.md) | Complete the missing [hardware records](docs/DEVICES.md#remaining-evidence). |
| TG-006 / A01 · Physical ARM | [OnePlus rehearsal](icm/runs/s2-generation/03-validation.md#physical-oneplus-rehearsal) | Run on physical 4 GB ARM64 at context 512, up to 128 tokens or EOS. |
| TG-007–009 · Native | [Exports](docs/BENCHMARK.md), [ARM dispatch](docs/NATIVE.md) and [arena](docs/MEMORY.md#native-buffer-budget) | Compare matched CPU baselines and complete the separate endurance run. |
| TG-010–012 · Web | [Browser paths](docs/WEB.md), [three GPU families](docs/DEVICES.md) and [RTX fix](research/prefill/RTX.fr.md) | Verify Android offline recovery, held-out quality and sustained performance before release. |
| TG-012 / TG-013 · Mobile research | [Desktop controls](research/scaling/README.md) with external inference | [4B, 9B, 27B, conversations, reasoning and MoE](#mobile-scaling-experiments). [First OnePlus sessions](research/hybrid/ONEPLUS.md) used external inference; the checks below stay open. |

[Web MVP · S3–S6](#web-mvp) · [Mobile beta and production · S7+](#mobile-beta-and-production)
· [Engineering history](CHANGELOG.md)

## Done — foundation (development baseline, not a release)

- [x] <!-- eta:S0/workspace:2 --> Bootstrap a dependency-free Rust workspace and BDD registry.
- [x] <!-- eta:S0/kernels:3 --> Synthetic binary/ternary GEMV, scalar reference and portable bit-plane kernel.
- [x] <!-- eta:S0/memory-ledger:2 --> Checked memory ledger, deterministic tests and independent Python oracle.
- [x] Borrowed GGML Q1_0 tensor-payload decoder and reference F32 projection.
- [x] <!-- eta:S0/ci:2 --> Linux x86-64/ARM64 Rust tests and small release-mode benchmark smoke tests.
- [x] <!-- eta:S0/wasm-compile:1 --> WASM32 core compilation check (not execution).
- [x] Agent context map, ICM gates and initial work item.
- [x] [Edge study](research/edge/RESULTS.fr.md) for TG-008/009/010/015 with
  hosted CPU/Chrome microbenchmarks, numerical stress tests and real-weight probes.
- [x] [LaTeX edition](research/edge/paper/) and [verified PDF build](https://github.com/jeremienunez/tacosGPU/actions/runs/51401967662)
  with data-derived figures, BibTeX and a reproducible compilation guide.
- [x] [Magnitude study](research/magnitude/RESULTS.fr.md) for TG-008/011/012/015: what
  to take from that engine, its [lines](research/magnitude/SOURCES.md), and our Q1_0
  projections against the memory line of the desk computer. Eight ranked experiments.
- [x] [HorizonKV study](research/horizonkv/RESULTS.fr.md) for TG-014/015: what to take
  from that KV cache, its [lines](research/horizonkv/SOURCES.md), what each rounding
  loses and what each cache weighs. Six ranked experiments.
- [ ] With the long contexts and the compaction, model by model (owner's decision of
  31 December 2026): the [KV tiers probe](research/horizonkv/RESULTS.fr.md) ran at 512
  positions on 1 January 2027, found its two controls again and was judged by its
  [rule](research/horizonkv/criteria.md). Open: 8,192 positions, four models and the recall
  of numbers placed far, in the [threshold study](research/kv-threshold/criteria.md); then
  the three ways to shorten a context (part 8 of the findings).
- [x] [Tree of conjectures](research/conjectures/RESULTS.fr.md) over the whole R&D record:
  65 conjectures, each with what it forbids and a test on the recorded data. The
  [computed tree](research/conjectures/ARBRE.fr.md) gives 19 refuted, 6 contested, 26
  standing and 14 untested. Two trials on the desk computer, rules written first.
- [ ] Run the tests that the tree leaves open, in the order the owner chooses: its
  [programme](research/conjectures/RESULTS.fr.md#programme-de-tests) groups them by what
  each needs (phone, ARM machine, several GPUs, a model on the desk computer, the desk
  computer alone). Write each rule in [criteria.md](research/conjectures/trials/criteria.md)
  before the measurement, then run `falsify.py` again.
- [ ] TG-013 — [the command line reads the values of the model in its file](icm/runs/s7-model-values/01-scope.md):
  the context of the 1.7B goes up to the 32,768 tokens that its file declares, and
  `--set NAME=VALUE` gives any setting. In `main` by pull request 72, hosted checks passed,
  ARM64 included. [The web module](icm/runs/s7-model-values/03-validation.md#the-web-module)
  takes its context when it is created, and nothing of ours bounds it: pull request 73 from
  `feature/tg-013-web-context`, checked on the desk computer and in Chrome. Its correction
  on `correction/tg-013-web-context/pr-73` removes the two defaults that the slice had named:
  the caller gives the context and the quota. A second one, on
  `correction/tg-013-web-context/pr-73-02`, answers a review: asked by name where it cannot
  serve, the WebGPU variant refuses another context before the processor stands in. Both
  are merged into the feature, as `5f64121` and `9a84033`, and pull request 73 passed its
  17 hosted checks on the result. The rest of that review is corrected and merged there
  too: [the page](icm/runs/s7-request-capacity/03-validation.md) by pull request 76,
  [the command line](icm/runs/s7-budget-before-opening/03-validation.md) by 77, the bench by 78
  and the tree of conjectures by 79. Pull request 73 is in `main`, as `6ac0dc3`. So is 84, as
  `d155e53`:
  [the model file gives the context and the generation](icm/runs/s7-default-config/03-validation.md)
  of the command line, whose other defaults stand in one file. So is 87, as `6b6651d`: [the web
  module follows the same rule](icm/runs/s7-file-capacities/03-validation.md), and the capacities
  of the reader are counted in the file. On `feature/tg-013-execution-plan`, [the plan of a model
  on a graphics card](icm/runs/s7-hybrid-engine/03-validation.md) is counted from the file, for
  the 1.7B and the hybrid files; it is in `main` by 90. By 91, [the web module of a card
  follows that plan](icm/runs/s7-hybrid-engine/03-validation.md#the-kernels-and-the-page) for every
  published file. On `feature/tg-013-kv-follows-text`, [the keys and values take their places as the
  text goes on](icm/runs/s7-hybrid-engine/03-validation.md#the-keys-and-values-that-follow-a-text).
  On `feature/tg-013-native-gpu`, [a setting says what computes the
  tokens](icm/runs/s7-native-gpu/03-validation.md), and on `feature/tg-013-native-card` [a program
  computes on a graphics card without a browser](icm/runs/s7-native-gpu/03-validation.md#the-program).
  Open: two gaps of the 4B whose cause is not proved; keys and values in fewer than 32 bits on a card;
  on the processor in the browser, rows past the 2 GiB of 32-bit WebAssembly, which stop the
  context at 9,359 tokens.
- [ ] TG-012 — [four lanes to a row](icm/runs/s7-site-hybrids/03-validation.md#four-lanes-to-a-row) on
  phones and ARM machines, for the 1.7B alone since `feature/tg-013-hybrid-lanes`. Open: [the 9B on a
  phone](icm/runs/s7-site-hybrids/03-validation.md#the-9b-on-my-phone-in-4-bits) with sixteen lanes and `h4`.
- [ ] TG-013 — on an Intel card, a prompt that the native program reads by batches does not leave the recurrent memory
  [to the bit](icm/runs/s7-site-hybrids/03-validation.md#four-lanes-to-a-row): find the operation that the
  compiler merges, or say the gap that a card may have.
- [ ] TG-012 — the [files of the former page](docs/WEBGPU.md#files-of-the-former-page) serve the
  prefill laboratory alone. Left to the owner: move the five to `research/prefill`, which alone
  reads them, or leave them in `web/gpu`.
- [ ] TG-013 — [the other engines in the bench](icm/runs/s7-competitor-baseline/01-scope.md):
  llama.cpp, LiteRT-LM, MNN, ExecuTorch and MLX, our engine as it is today and the laboratory
  witness each answer a short trial on the desk computer and on the phone. The findings of the
  review of 2026-12-31 are corrected by pull request 78. Open: the removal checked on the real
  phone; the short trials of the phone and the choices of threads, made again; the 16-bit cache
  of our engine and the pair against the laboratory witness, written in the campaign once both
  exist; the format of our cache, printed by our command line and our web module and sent to the
  page, without which a pair of ours stays inconclusive; the share of an engine that sits in the
  swap of the phone, written for each pass; the campaign itself on both devices; its table. Done on
  2027-01-01: the points of load, the format of the cache on each line, and the rule for a gain
  (E45 to E49), corrected after the inspection of pull request 83.
- [x] TG-017 — [the tree as a check of the repository](icm/runs/s7-conjecture-tree/01-scope.md):
  `scripts/check_conjectures.py` fails on a stale tree, a refuted root, a leaf that names a
  missing scenario, a measured scenario given as passed too early, or a trial rule changed
  after its measure. It is in the hosted checks and in the scope and validation stages;
  scenarios W03, A02, T01 and K01 name the leaves that decide them. In `main` by pull request
  72, hosted checks passed, ARM64 and WASM included.
- [ ] TG-017 — [what a verdict of the tree may rest on](icm/runs/s7-conjecture-evidence/01-scope.md):
  missing data leave a leaf untested, the repeats of one session contest without refuting, and a
  parent is read again when a child set aside is contradicted. Corrected by pull request 79.
  Open: the owner reads the eight corrected sentences; the order of the tests that the tree
  leaves open.

- [x] TG-017 — [integrity of the tree inputs](icm/runs/s7-conjecture-inputs/03-validation.md).
  The X1, W3, X3, M4 and X3b regression cases pass locally on the correction of #79 for #73.
  This changes no model result. The scientific review of the statements remains open.

Evidence for the runtime baseline: [CI run 51383659847](https://github.com/jeremienunez/tacosGPU/actions/runs/51383659847),
commit `5c45f09`. Documentation gates and later code require their own evidence.

## S0 and S1 — foundations and outstanding decisions

### TG-001 · GGUF v3 reader (merged, [pull request 1](https://github.com/jeremienunez/tacosGPU/pull/1))
[Scope / acceptance](icm/runs/s1-gguf-parser/01-scope.md). BDD G02–G10; [reader contract](docs/GGUF.md).
Evidence: [validation record](icm/runs/s1-gguf-parser/03-validation.md) and [CI run 51441475451](https://github.com/jeremienunez/tacosGPU/actions/runs/51441475451).

- [x] <!-- eta:S1/gguf-directory:3 --> Define a bounded, borrowed little-endian GGUF v3 reader and stable errors.
- [x] <!-- eta:S1/gguf-bounds:2 --> Read metadata and tensor directory with checked limits, offsets and alignment.
- [x] <!-- eta:S1/gguf-adversarial:2 --> Reject truncation, invalid UTF-8, duplicate names/keys, overlapping ranges,
  invalid dimensions, unsupported types and arithmetic overflow.
- [x] <!-- eta:S1/q1-payload:3 --> Select an actual Q1_0 tensor payload and pass it to the existing Q1Matrix;
  support the reference path's required F32/F16 tensors without conflating formats.
- [x] Add synthetic valid/adversarial BDD fixtures and independent expectations;
  preserve G01 as planned until a pinned real model is loaded.
- [x] Verify on x86-64, ARM64 and WASM compilation; record results in agent handoff.
- [x] Owner's review: bound the element count as upstream does, make the hostile
  fixture independent of the `usize` width, refuse duplicate test names, run the
  core tests as WASM32 under WASI in CI.
- [x] Owner's review: write the branch names and the correction cycle in
  [CONTRIBUTING](CONTRIBUTING.md) and AGENTS, merged as [correction pull request 2](https://github.com/jeremienunez/tacosGPU/pull/2).
- [x] Owner's request: file and folder layout rule (plain names, at most 200
  lines per code file, long tests excepted) in CONTRIBUTING and AGENTS, in the
  same correction pull request 2.
- [x] Owner's request: no code file over 200 lines. The reader is a folder of
  eleven files and the oracle is split, proposed as [correction pull request 3](https://github.com/jeremienunez/tacosGPU/pull/3);
  [check_layout.py](scripts/check_layout.py) refuses a longer file.
- [x] Run `check_layout.py` in CI: [run 51454131307](https://github.com/jeremienunez/tacosGPU/actions/runs/51454131307).
- [x] Test the 200-line limit on tracked and untracked accented filenames in [PR #4](https://github.com/jeremienunez/tacosGPU/pull/4).
- [x] Run the validations of pull request 1 again once all corrections are in
  the feature branch, then merge the feature into `main`: merged by the owner
  as `b95dacd`, [CI on main](https://github.com/jeremienunez/tacosGPU/actions/runs/51456720767) green.

### TG-002 · Reproducible model / licensing / baseline (S0, first slice merged, [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5); second slice merged, [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7); third slice merged, [pull request 10](https://github.com/jeremienunez/tacosGPU/pull/10))
[Scope of the first slice](icm/runs/s0-pinned-model/01-scope.md): pins, reference manifest and G01.
[Scope of the second slice](icm/runs/s0-reference-run/01-scope.md): run of the reference runtime, tokens and logits.
[Scope of the third slice](icm/runs/s0-memory-accounting/01-scope.md): the bytes that the model file fixes, counted from its directory.
- [x] <!-- eta:S0/license:1 --> Adopt the [MIT License](LICENSE) and document
  [third-party licenses](docs/LICENSING.md) and [notices](THIRD_PARTY_NOTICES).
  [Verification](icm/runs/s0-mit-license/03-validation.md).
- [x] <!-- eta:S0/pinned-model:2 --> Pin and [verify Bonsai 1.7B Q1_0 weights](https://github.com/jeremienunez/tacosGPU/actions/runs/51394689722) for the numerical lab.
- [x] <!-- eta:S0/tokenizer-pin:2 --> Pin the official tokenizer and chat template by revision, size and SHA-256, and the
  reference reader (`gguf-py` of llama.cpp) by revision: [model page](docs/MODEL.md),
  enforced by [fetch_pinned_model.sh](scripts/fetch_pinned_model.sh).
- [x] <!-- eta:S0/reference-runtime:3 --> Build and run the reference runtime on the pinned files for end-to-end testing.
  llama.cpp at the pinned revision is built from its source and run on the pinned model on
  x86-64 and native ARM64 by its own workflow: [reference page](docs/REFERENCE.md),
  [run 51483346636](https://github.com/jeremienunez/tacosGPU/actions/runs/51483346636), [record](icm/runs/s0-reference-run/03-validation.md).
  Merged into `main` as `e032301` through [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7).
- [x] <!-- eta:S0/reference-records:3 --> Define reproducible prompts and record reference tokens and logits:
  [20 prompts](fixtures/bonsai-1.7b/prompts.json) and [what the runtime computes on them](fixtures/bonsai-1.7b/README.md),
  reproduced line for line on x86-64 and within a measured tolerance on ARM64. Same pull request.
- [x] Owner's review of pull request 7: a row with a NaN or an infinity is refused before
  anything is recorded; a pinned source with files that Git was told not to compare is
  refused, for the runtime and for the reader; a kept directory that is not the run of
  the current prompts is refused. [Pull request 8](https://github.com/jeremienunez/tacosGPU/pull/8)
  merged into the feature at [`87111bf`](https://github.com/jeremienunez/tacosGPU/commit/87111bf13329b6b6ec7032705cbbee9bb51adc4d).
- [x] [Pull request 9](https://github.com/jeremienunez/tacosGPU/pull/9) rejects failed Git index checks in both
  fetchers and bounds the kept prompt read. See the [before and after tests](icm/runs/s0-reference-run/03-validation.md#second-correction).
  Merged into the feature at `032a7b8`.
- [x] Check all three workflows on the feature commit that includes both corrections:
  on `032a7b8`, runs [51604045130](https://github.com/jeremienunez/tacosGPU/actions/runs/51604045130), [51604045156](https://github.com/jeremienunez/tacosGPU/actions/runs/51604045156) and [51604044999](https://github.com/jeremienunez/tacosGPU/actions/runs/51604044999)
  passed on x86-64 and native ARM64. The owner then merged
  [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7) into `main` as `e032301`; CI on `main` green
  ([51605669397](https://github.com/jeremienunez/tacosGPU/actions/runs/51605669397), [51605669483](https://github.com/jeremienunez/tacosGPU/actions/runs/51605669483), [51605669358](https://github.com/jeremienunez/tacosGPU/actions/runs/51605669358)).
- [x] <!-- eta:S0/model-memory:2 --> Model memory accounting: weights, scales, stored tokenizer, one row of logits and
  KV cache counted from the directory of the file, for a chosen context, and fed to the
  ledger. [Memory page](docs/MEMORY.md), BDD M04–M08. On the pinned file the crate and an
  independent Python computation agree on x86-64 and native ARM64:
  runs [51610029589](https://github.com/jeremienunez/tacosGPU/actions/runs/51610029589) and [51610029483](https://github.com/jeremienunez/tacosGPU/actions/runs/51610029483), [record](icm/runs/s0-memory-accounting/03-validation.md).
  Merged into `main` as `51a2846` through [pull request 10](https://github.com/jeremienunez/tacosGPU/pull/10). Arithmetic, not measured memory.
- [x] Cover the four [PR 10](https://github.com/jeremienunez/tacosGPU/pull/10) review findings in
  [PR 11](https://github.com/jeremienunez/tacosGPU/pull/11). Check K/V indices after gaps, stop M08
  at the first tensor, reject invalid tokenizer lengths and keep reference
  checks read-only. [Regression evidence](icm/runs/s0-memory-accounting/03-validation.md#correction-for-pr-10).
  Merged into the feature at `b097254`.
- [x] Check both workflows on the feature commit that includes the correction: on `b097254`,
  runs [51628658627](https://github.com/jeremienunez/tacosGPU/actions/runs/51628658627) and [51628658699](https://github.com/jeremienunez/tacosGPU/actions/runs/51628658699) passed on x86-64 and native ARM64,
  WASM32 included. The owner then merged [pull request 10](https://github.com/jeremienunez/tacosGPU/pull/10) into `main` as `51a2846`;
  CI on `main` green ([51629066498](https://github.com/jeremienunez/tacosGPU/actions/runs/51629066498), [51629066510](https://github.com/jeremienunez/tacosGPU/actions/runs/51629066510)).
- [x] <!-- eta:S0/kv-decision:1 --> The owner chose [separate KV reporting](docs/MEMORY.md#nfr-03-and-the-kv-cache)
  for NFR-03. Include KV in admission and total memory. This closes the
  accounting decision only.
- [ ] <!-- eta:S0/device-metadata:1 --> Complete the target-device inventory.
  [OnePlus, NVIDIA and Intel](docs/DEVICES.md) are recorded. The
  [target list](docs/PO.md#8-protocole-de-benchmarks) still needs a modest
  Android phone, 4 GB ARM board or equivalent, and iPhone coverage.
- [x] <!-- eta:S0/device-baseline:3 --> Record real ARM and BitGPU browser baseline on identical model, quality and workload.
  [OnePlus control](research/baseline/README.md) on Bonsai 1.7B, 15 input
  IDs, 512 slots and 128 identical output IDs in all 54 observations.
  Native and WASM used F32 activations. The two paired Adreno campaigns
  used INT8 for both engines. Only compare within each matched pair.
  [Longer GPU inputs](docs/DEVICES.md#webgpu-generation), sustained trials
  and independent quality checks have separate scope.
- [x] Exercise the actual pinned GGUF directory and close G01 only on evidence.
  The [G01 test](crates/tacosgpu-core/tests/model.rs) reads the whole file and agrees with the
  [reference manifest](fixtures/bonsai-1.7b/README.md) on x86-64 and native ARM64:
  [run 51463093674](https://github.com/jeremienunez/tacosGPU/actions/runs/51463093674), [record](icm/runs/s0-pinned-model/03-validation.md).
  Merged into `main` as `eb73e04` through [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5).
- [x] Owner's review of pull request 5: a failed download keeps the previous file, a cached
  reference reader is verified before reuse, the reference script hashes in pieces and needs
  Python 3.11; a directory in the place of a pinned file is refused before any download.
  Regression tests first; merged into the feature as `5066c04` through [correction pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6).
- [x] Merge correction pull request 6 into the feature, run the validations of pull request 5
  again (runs [51472656516](https://github.com/jeremienunez/tacosGPU/actions/runs/51472656516) and [51472656537](https://github.com/jeremienunez/tacosGPU/actions/runs/51472656537)), then merge into `main`:
  done at the owner's request as `eb73e04`, CI on `main` green ([51472958985](https://github.com/jeremienunez/tacosGPU/actions/runs/51472958985), [51472959046](https://github.com/jeremienunez/tacosGPU/actions/runs/51472959046)).

TG-002 can run alongside synthetic fixture work; publishing weights to Git is forbidden.

### TG-003 · Toolchain hygiene
[Scope of the first slice](icm/runs/s0-toolchain-hygiene/01-scope.md): formatting, Clippy and the minimum Rust version checked in CI.
Evidence: [validation record](icm/runs/s0-toolchain-hygiene/03-validation.md). Merged into `main` as `6207280` through [pull request 12](https://github.com/jeremienunez/tacosGPU/pull/12);
CI on `main` green ([51634521710](https://github.com/jeremienunez/tacosGPU/actions/runs/51634521710), [51634521768](https://github.com/jeremienunez/tacosGPU/actions/runs/51634521768)).

- [x] Add a [Code of Conduct](CODE_OF_CONDUCT.md), update the
  [contribution guide](CONTRIBUTING.md) and validate the
  [issue form](.github/ISSUE_TEMPLATE/report.yml) locally.
  [Checks and limits](icm/runs/s0-community/03-validation.md).
- [x] Check formatting and Clippy on a Rust runner; fix failures separately.
  The checks came first: their [run](https://github.com/jeremienunez/tacosGPU/actions/runs/51629748381) failed on the five files that
  predate [rustfmt.toml](rustfmt.toml), with Clippy clean. The files were formatted in a later
  commit and [the run on it](https://github.com/jeremienunez/tacosGPU/actions/runs/51631134146) is green.
- [x] Establish CI regression gates without adding runtime dependencies: the jobs
  `lint` and `minimum-rust` of [ci.yml](.github/workflows/ci.yml). Performance gates belong to TG-007.
- [x] Bring the kernel file under the [layout rule](CONTRIBUTING.md): `matrix.rs` (258 lines)
  is the folder [matrix/](crates/tacosgpu-core/src/matrix/) of six files, 25 to 80 lines each.
- [x] Second slice, [scope](icm/runs/s0-edge-study-layout/01-scope.md): the two programs of the edge study
  are under 200 lines, by moving code. `research/edge/lab.rs` (239 lines) is the entry, 72 lines, of the
  folder [lab/](research/edge/lab/) of three files; `research/edge/model_probe.py` (267 lines) holds 184 and
  its arithmetic is in [model_probe_math.py](research/edge/model_probe_math.py). [check_layout.py](scripts/check_layout.py)
  holds no file at a length of its own any more. Same values before and after, also against the
  published figures, and the study's two workflows pass ([51636603272](https://github.com/jeremienunez/tacosGPU/actions/runs/51636603272), [51636607326](https://github.com/jeremienunez/tacosGPU/actions/runs/51636607326)):
  [validation record](icm/runs/s0-edge-study-layout/03-validation.md). Merged into `main` as `6eb91b7` through [pull request 13](https://github.com/jeremienunez/tacosGPU/pull/13);
  CI on `main` green ([51638560853](https://github.com/jeremienunez/tacosGPU/actions/runs/51638560853)).
  The Rust files of the edge study are outside the workspace: the format check does not cover them.

## S2 — reference inference

### TG-004 · Reference operators
[Scope of the first slice](icm/runs/s2-row-operators/01-scope.md): the operators that act on one row of values. BDD O01–O07; [operators page](docs/OPERATORS.md).
Evidence: [validation record](icm/runs/s2-row-operators/03-validation.md) and CI runs [51648216615](https://github.com/jeremienunez/tacosGPU/actions/runs/51648216615), [51648290234](https://github.com/jeremienunez/tacosGPU/actions/runs/51648290234).
Merged into `main` as `f041b0b` through [pull request 14](https://github.com/jeremienunez/tacosGPU/pull/14), with its correction [pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15);
CI on `main` green ([51662075689](https://github.com/jeremienunez/tacosGPU/actions/runs/51662075689)).

- [x] <!-- eta:S2/row-operators:3 --> First slice: RMS normalization, gated activation (SwiGLU), softmax and residual
  addition, in place, with typed refusals, and a square root and an exponential that need
  no standard library. The expected 32-bit words come from a Python oracle that shares no
  code with the crate and checks each word against exact arithmetic; the same words are
  found on x86-64, ARM64 and WASM32. 57 deliberate faults: 54 caught, 3 that change no
  result on any 32-bit float.
- [x] Owner's review of pull request 14: a product that falls under the smallest normal
  float loses its digits before the gain multiplies it (0 where the exact result is
  2.38e-7, 16,777,215 steps); the exact checks of the oracle accepted six kinds of wrong
  value; O07 lacked a NaN in a later row. Tests first, red in [run 51652351655](https://github.com/jeremienunez/tacosGPU/actions/runs/51652351655);
  corrected on `correction/tg-004-row-operators/pr-14`, proposed as
  [correction pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15), green in [run 51654041178](https://github.com/jeremienunez/tacosGPU/actions/runs/51654041178). The loss is stated and
  checked, not removed: the operators keep the order of the reference runtime's scalar
  code, a decision left to the owner.
- [x] Owner's review of pull request 15: the oracle still accepted 0.99999994 for exp(0)
  and a result that is not zero for a gate at -88.73 or under. Tests first, red in
  [run 51657175074](https://github.com/jeremienunez/tacosGPU/actions/runs/51657175074); corrected as written on the same branch, with two checks of
  the same kind in a commit of their own; green in [run 51657892859](https://github.com/jeremienunez/tacosGPU/actions/runs/51657892859).
- [x] Correction merged into the feature branch as `b0b496e` on the owner's word; the
  validations of pull request 14 passed again there ([51659782524](https://github.com/jeremienunez/tacosGPU/actions/runs/51659782524), [51659791342](https://github.com/jeremienunez/tacosGPU/actions/runs/51659791342), and a
  full local run); the owner then merged the feature into `main` as `f041b0b`.
- [x] <!-- eta:S2/positions:3 --> Second slice: embedding lookup and rotary positions (RoPE) with the extended
  positions (YaRN) of the pinned model, and a logarithm, a sine and a cosine that need no
  standard library. BDD P01–P07; [positions page](docs/POSITIONS.md);
  [scope](icm/runs/s2-embedding-rope/01-scope.md). The expected 32-bit words come from a second Python
  oracle that requires each compared word to be the one that exact arithmetic fixes; the
  same words are found on x86-64, ARM64 and WASM32. 103 deliberate faults in the Rust
  code: 93 caught, 10 that change no result on any 32-bit float. 71 faults in the second
  writing: 67 stopped by the oracle, 4 that change no line. Evidence:
  [validation record](icm/runs/s2-embedding-rope/03-validation.md) and CI runs [51680740352](https://github.com/jeremienunez/tacosGPU/actions/runs/51680740352),
  [51680842878](https://github.com/jeremienunez/tacosGPU/actions/runs/51680842878). Proposed as [pull request 16](https://github.com/jeremienunez/tacosGPU/pull/16).
- [x] Owner's review of pull request 16: the exact check of the plan refused a step
  between pairs of exactly 1, the right one for a base one word over 1 and a head of 8;
  P07 tried a result out of the 32-bit range in the first value of a pair only. Tests
  first, red in [run 51766377252](https://github.com/jeremienunez/tacosGPU/actions/runs/51766377252); corrected as written on
  `correction/tg-004-embedding-rope/pr-16`, with three additions of the same kind in
  commits of their own; proposed as [correction pull request 17](https://github.com/jeremienunez/tacosGPU/pull/17), green in
  [run 51771101152](https://github.com/jeremienunez/tacosGPU/actions/runs/51771101152). Left to the owner: with an extension and a base
  within 64 words of 1, the oracle still refuses the plan on its pairs.
- [x] Correction merged into the feature branch as `d46cc55` on the owner's word; the
  validations of pull request 16 passed again there ([51773725607](https://github.com/jeremienunez/tacosGPU/actions/runs/51773725607), [51773730204](https://github.com/jeremienunez/tacosGPU/actions/runs/51773730204), and a
  full local run); the owner then merged the feature into `main` as `a8f4606`, CI green
  there ([51775021335](https://github.com/jeremienunez/tacosGPU/actions/runs/51775021335)).
- [x] <!-- eta:S2/attention:5 --> Third slice: grouped-query attention (GQA): the shape of the heads and the scale
  of the scores, the shares of one head, and the attention of one token over the tokens
  that it sees, with 16 heads of queries on 8 heads of keys and values as the pinned
  model has. BDD C01–C06; [attention page](docs/ATTENTION.md);
  [scope](icm/runs/s2-attention/01-scope.md). The expected 32-bit words come from a third Python
  oracle that requires each word to be the one that the same operations give on
  fractions; the same words are found on x86-64, ARM64 and WASM32. 88 deliberate faults
  in the Rust code and the fixture, and 103 in the second writing, the exact checks and
  the program: all caught. 16,466 right results at the edges: none refused by a check.
  Evidence: [validation record](icm/runs/s2-attention/03-validation.md) and CI runs
  [51788325038](https://github.com/jeremienunez/tacosGPU/actions/runs/51788325038), [51788412675](https://github.com/jeremienunez/tacosGPU/actions/runs/51788412675). Proposed as
  [pull request 18](https://github.com/jeremienunez/tacosGPU/pull/18).
- [x] Owner's review of pull request 18: the test of the mask of the reference added
  its exponentials with `sum()`, which adds another way from Python 3.12 on (`3f1fa01e`
  for `3f1fa01f` on the case of the review); the second writing rounded the size of a
  head twice (scale `323504f3` for `323504f2` with 2^53 + 2^29 + 1 values); the page did
  not say that the mask supposes finite scores. Tests first, red in
  [run 51798497248](https://github.com/jeremienunez/tacosGPU/actions/runs/51798497248); corrected as written on `correction/tg-004-attention/pr-18`,
  with additions of the same kind in commits of their own; proposed as
  [correction pull request 19](https://github.com/jeremienunez/tacosGPU/pull/19), green in [run 51802952428](https://github.com/jeremienunez/tacosGPU/actions/runs/51802952428). Left to the
  owner: the same rounding in the second writing of the positions, which changes nothing
  that is written or read.
- [x] Correction merged into the feature branch as `9309be4` on the owner's word; the
  validations of pull request 18 passed again there ([51804684598](https://github.com/jeremienunez/tacosGPU/actions/runs/51804684598), [51804688751](https://github.com/jeremienunez/tacosGPU/actions/runs/51804688751), and a
  full local run); the owner then merged the feature into `main` as `9c958b6`, CI green
  there ([51807071939](https://github.com/jeremienunez/tacosGPU/actions/runs/51807071939)).

### TG-005 · Model and session

- [x] <!-- eta:S2/configuration:3 --> First slice: the configuration of a model, read from the directory of its file
  before any weight: its figures, the plan of its attention and of its positions, and
  the 13 sorts of tensors that a block needs, each stored as the engine reads it. Every
  key is required; a key of the `qwen3.` or `prism.` family or a tensor that the engine
  does not read gives no configuration. BDD R01–R05; [configuration page](docs/CONFIGURATION.md);
  [scope](icm/runs/s2-model-configuration/01-scope.md). The expected lines come from a second writing in
  Python, from the reference manifest; a small model with a different size in each place
  shows a dimension taken for another. 67 deliberate faults in the Rust code, each
  caught, one of them as 32-bit WebAssembly only; 53 in the script, each caught but one
  that changes nothing and is shown so. CI green on `8d81e36`: R01 to R04 on x86-64,
  native ARM64, WASM32 and Rust 1.81 ([51815592369](https://github.com/jeremienunez/tacosGPU/actions/runs/51815592369), [51815626727](https://github.com/jeremienunez/tacosGPU/actions/runs/51815626727)), R05 on the
  real file on both architectures ([51815626743](https://github.com/jeremienunez/tacosGPU/actions/runs/51815626743)). Proposed as [pull request 20](https://github.com/jeremienunez/tacosGPU/pull/20).
  Evidence: [validation record](icm/runs/s2-model-configuration/03-validation.md).
- [x] Owner's review of pull request 20: no blocking fault in the Rust engine; in the
  Python validation, the script wrote a configuration for a manifest whose file the
  reader refuses (a feed-forward of 513 values: rows that are not whole blocks); it
  checked neither the bytes nor the blocks of a tensor; it read `STRING:5` as a list of
  tokens; and in the shared parser a field `kind=Q1_0` replaced a declared `F32`. Tests
  first, red in runs [51822607158](https://github.com/jeremienunez/tacosGPU/actions/runs/51822607158), [51822665402](https://github.com/jeremienunez/tacosGPU/actions/runs/51822665402) and [51826892860](https://github.com/jeremienunez/tacosGPU/actions/runs/51826892860); corrected as written on
  `correction/tg-005-model-configuration/pr-20`, with additions of the same kind in
  commits of their own, among them the header line of a manifest; the two optional
  remarks done: the unread key looked for in the index of keys, and a limit of 256
  values in a head for the script. Proposed as [correction pull request 21](https://github.com/jeremienunez/tacosGPU/pull/21), green in
  runs [51833426965](https://github.com/jeremienunez/tacosGPU/actions/runs/51833426965) and [51833426918](https://github.com/jeremienunez/tacosGPU/actions/runs/51833426918). Left to the owner: the value of that limit, and what
  a manifest states that no script reads.
- [x] Owner's review of [pull request 21](https://github.com/jeremienunez/tacosGPU/pull/21) (#21): the script opened the manifest twice, and a file
  replaced in between gave the lines of one version under the header of another
  (version 2, then a gain of 1,020 bytes: each refused alone, the 38 lines together).
  Test first, red in runs [51849199203](https://github.com/jeremienunez/tacosGPU/actions/runs/51849199203) and [51849203331](https://github.com/jeremienunez/tacosGPU/actions/runs/51849203331); corrected as written: the
  manifest is read once, and its lines go to the parser and to the check of the header
  line. Green in runs [51849995450](https://github.com/jeremienunez/tacosGPU/actions/runs/51849995450) and [51849995443](https://github.com/jeremienunez/tacosGPU/actions/runs/51849995443). #21 is named here, in the
  changelog and in the ICM, and rows R03 and R04 of the BDD matrix point to the run of
  their new cases. Evidence: [validation record](icm/runs/s2-model-configuration/03-validation.md), section "Review of pull
  request 21".
- [x] Correction merged into the feature branch as `62140a2` on the owner's word; the
  validations of pull request 20 passed again there ([51851862853](https://github.com/jeremienunez/tacosGPU/actions/runs/51851862853), [51851866793](https://github.com/jeremienunez/tacosGPU/actions/runs/51851866793), on the real
  file [51851866789](https://github.com/jeremienunez/tacosGPU/actions/runs/51851866789), and a full local run); the owner then merged the feature into `main`
  as `0ca192e`, CI green there ([51859772440](https://github.com/jeremienunez/tacosGPU/actions/runs/51859772440), [51859772486](https://github.com/jeremienunez/tacosGPU/actions/runs/51859772486)).
- [x] <!-- eta:S2/weights:3 --> Second slice: the weights of the file, as the views of its tables and gains that the
  operators read. Nothing is copied. Every payload must be whole, then every scale and
  every gain a finite number, checked once at reading; a file that fails gives no weight
  and the refusal names the tensor. BDD V01–V04; [weights page](docs/WEIGHTS.md);
  [scope](icm/runs/s2-model-weights/01-scope.md). The expected views come from a second writing in Python, which
  writes the file of a small model and reads it back; on the pinned file every weight is
  held against the checksums of the reference reader. 39 deliberate faults in the Rust
  code and 42 in the script, each caught. CI green on `78eecb4`: V01 to V03 on x86-64,
  native ARM64, WASM32 and Rust 1.81 ([51868781586](https://github.com/jeremienunez/tacosGPU/actions/runs/51868781586), [51868867030](https://github.com/jeremienunez/tacosGPU/actions/runs/51868867030)), V04 on the
  real file on both architectures ([51868866991](https://github.com/jeremienunez/tacosGPU/actions/runs/51868866991)). Proposed as [pull request 22](https://github.com/jeremienunez/tacosGPU/pull/22) (#22).
  Evidence: [validation record](icm/runs/s2-model-weights/03-validation.md).
- [x] Owner's review of [pull request 22](https://github.com/jeremienunez/tacosGPU/pull/22) (#22): the Python script of the weights took any
  manifest that the configuration accepts, and the manifest of the pinned model
  (1,720,028,160 values) made it draw weights until the memory was exhausted
  (`MemoryError` with 48 MiB). Tests first, red in run [51935591578](https://github.com/jeremienunez/tacosGPU/actions/runs/51935591578); corrected as
  written on `correction/tg-005-model-weights/pr-22`: a model of more than 2,000,000
  values is refused in words before its file is started, and no record is written. The
  small model (1,313,536 values) is still recorded, a model of exactly 2,000,000 too.
  One addition of the same kind in a commit of its own; 17 deliberate faults, each
  caught; the limit is in the [weights page](docs/WEIGHTS.md). Proposed as [correction pull request 23](https://github.com/jeremienunez/tacosGPU/pull/23)
  (#23), green in runs [51937247977](https://github.com/jeremienunez/tacosGPU/actions/runs/51937247977) and [51937254079](https://github.com/jeremienunez/tacosGPU/actions/runs/51937254079). Left to the owner: the ceiling
  counts values, not bytes of memory. Evidence: [validation record](icm/runs/s2-model-weights/03-validation.md),
  section "Review of pull request 22".
- [x] Owner's review of [pull request 23](https://github.com/jeremienunez/tacosGPU/pull/23) (#23), with his word for its merge once done:
  the case of `--check` for the pinned model gave the committed record to the script and
  looked at another path; replaced by the case that he writes, which checks a copy and
  requires its bytes. One case of the same kind in a commit of its own. The largest
  count of tokens, 2^55 − 1, holds `for an embedding width of 256`; a width of 128 lets
  2^56 − 1 through. The description of #23 names the commit that brought the defect,
  `e304017`, and the review of #22 at `fe5b72e`. Green in runs [51942567934](https://github.com/jeremienunez/tacosGPU/actions/runs/51942567934) and
  [51942572420](https://github.com/jeremienunez/tacosGPU/actions/runs/51942572420). Evidence: [validation record](icm/runs/s2-model-weights/03-validation.md), section "Review of pull
  request 23".
- [x] Correction merged into the feature branch as `3f03fc1` on the owner's word; the
  validations of pull request 22 passed again there ([51943614020](https://github.com/jeremienunez/tacosGPU/actions/runs/51943614020), [51943617604](https://github.com/jeremienunez/tacosGPU/actions/runs/51943617604), on the real
  file [51943617578](https://github.com/jeremienunez/tacosGPU/actions/runs/51943617578), and a full local run); the owner then merged the feature into `main`
  as `3a43ec7`, CI green there ([51947846318](https://github.com/jeremienunez/tacosGPU/actions/runs/51947846318), [51947846316](https://github.com/jeremienunez/tacosGPU/actions/runs/51947846316)).
- [x] <!-- eta:S2/block:5 --> Third slice: one token through one block, with these weights, and the scores of the
  output. The product of a table by a row adds its 32-bit products in a 64-bit sum that
  is rounded once, as the attention does. A block takes its figures from its weights;
  the caller owns every row, and one working row, counted by the configuration, serves
  all its steps. Nothing is allocated. BDD B01–B07; [block page](docs/BLOCK.md);
  [scope](icm/runs/s2-block/01-scope.md). The expected words come from a second writing in Python on the
  small model, each result through an exact check; five written rows tell the definition
  from ten other ways to add. On the pinned file, B07 holds the first block within
  0.0001 of the values that another engine, BitGPU, publishes for 12 tokens. 101
  deliberate faults in the Rust code, 97 in the script and 31 in the script of the
  reference values, each caught. CI green on `98d2b5a`: B01 to B06 on x86-64, native
  ARM64, WASM32 and Rust 1.81 ([51967101021](https://github.com/jeremienunez/tacosGPU/actions/runs/51967101021), [51967105351](https://github.com/jeremienunez/tacosGPU/actions/runs/51967105351)), B07 on the real file on
  both architectures ([51967105333](https://github.com/jeremienunez/tacosGPU/actions/runs/51967105333)). Proposed as [pull request 24](https://github.com/jeremienunez/tacosGPU/pull/24) (#24).
  Evidence in the [validation record](icm/runs/s2-block/03-validation.md).
  The [licensing guide](docs/LICENSING.md) records the source and MIT
  attribution of the BitGPU data used for B07.
- [x] Owner's review of [pull request 24](https://github.com/jeremienunez/tacosGPU/pull/24) (#24) at `5a82d14`: no blocking
  fault, four remarks of the third priority. The page promised of positions more than
  B07 shows, and neighbouring positions share a table from 16,777,216 on; two files
  that the workflow of the real model depends on were in neither of its lists of paths;
  the script did not refuse a record where a token saw nothing of those before it,
  though it said so; `reverse` and `pairs` passed for each other on the sums made by
  hand. Corrected on `correction/tg-005-block/pr-24`, tests first: the page and B07 say
  what is tested, and B03 holds the shared table; both paths are listed, and
  [a test](https://github.com/jeremienunez/tacosGPU/blob/2397380a7cb3a5f6a29a5f41adbf32c1b5d34c57/scripts/tests/test_workflow_paths.py) holds the lists; the record holds the second token alone, 38 lines,
  which the engine builds too in B03; 29 sums, where no way passes for another.
  Proposed as [pull request 25](https://github.com/jeremienunez/tacosGPU/pull/25) (#25), green in runs
  [51975294800](https://github.com/jeremienunez/tacosGPU/actions/runs/51975294800) and [51975381401](https://github.com/jeremienunez/tacosGPU/actions/runs/51975381401), on the real file [51975381420](https://github.com/jeremienunez/tacosGPU/actions/runs/51975381420). The whole of the validation was
  not replayed, on the owner's word. Evidence: [validation record](icm/runs/s2-block/03-validation.md#review-of-pull-request-24-ce4910c-to-5151e47). Left to
  the owner: 18 modules that the scripts of that workflow import in chain are not in
  its lists.
- [x] Correction merged into the feature branch as `a738cf8` on the owner's word; the
  checks of pull request 24 passed again there ([51976394092](https://github.com/jeremienunez/tacosGPU/actions/runs/51976394092), [51976401443](https://github.com/jeremienunez/tacosGPU/actions/runs/51976401443), on the real
  file [51976401442](https://github.com/jeremienunez/tacosGPU/actions/runs/51976401442)), read and not replayed locally; the owner then merged the feature into
  `main` as `c08c1ad`, CI green there ([51976900479](https://github.com/jeremienunez/tacosGPU/actions/runs/51976900479), [51976900473](https://github.com/jeremienunez/tacosGPU/actions/runs/51976900473)).
- [x] <!-- eta:S2/tokenizer:5 --> Fourth slice: the tokenizer of a model file, from a text to its tokens and from a
  token back to its bytes. The lists stay in the file, the caller lends every row, and
  nothing is allocated. The markers of a text are read in one of three ways, with none
  for what a person typed. The cut into pieces reads the class of a character in one of
  two tables, 8,328 bytes or, behind a feature, 4,473. BDD D01–D11;
  [tokenizer page](docs/TOKENIZER.md); [scope](icm/runs/s2-tokenizer/01-scope.md). The owner's study of the cut of Unicode
  text, of 2026-12-26, is taken in: its two tables byte for byte, its 52 texts, its
  campaign of 133,481 texts, its criteria. Every expected token and every expected end
  of a piece comes from a program of llama.cpp at the pinned revision: `llama-tokenize`
  for 111 texts with a small vocabulary and 122 with the pinned file, the cut of
  llama.cpp itself for the campaign, 3,583,260 ends without a difference, with each
  table. 136 deliberate faults in the Rust code, 135 caught by the usual run and one on
  the real file only; 47 with the tiny table and 115 in the scripts, each caught. CI
  green on `8410d36`: D01 to D07, D09 and D10 on x86-64, native ARM64, WASM32 and Rust
  1.81, with each table ([52007046815](https://github.com/jeremienunez/tacosGPU/actions/runs/52007046815), [52007053070](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053070)); D08 on the real file on both
  architectures ([52007053120](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053120)); D11 and the four records written again from llama.cpp
  on both ([52007053013](https://github.com/jeremienunez/tacosGPU/actions/runs/52007053013)). Proposed as [pull request 26](https://github.com/jeremienunez/tacosGPU/pull/26) (#26).
  Evidence in the [validation record](icm/runs/s2-tokenizer/03-validation.md).
  See the [notices](THIRD_PARTY_NOTICES) for the character tables and
  [fixture provenance](fixtures/tokenizer/README.md) for the study.
  At review time, one property of the merges required the real file
  and 18 modules were outside the real-model workflow path lists.
- [x] Merged by the owner into `main` as `fbc3634` on 2026-12-26, without a remark. CI
  green there: [52010905648](https://github.com/jeremienunez/tacosGPU/actions/runs/52010905648), six jobs; on the real file [52010905753](https://github.com/jeremienunez/tacosGPU/actions/runs/52010905753); llama.cpp built and the
  four records found again [52010905576](https://github.com/jeremienunez/tacosGPU/actions/runs/52010905576).
- [x] <!-- eta:S2/session:5 --> Fifth slice: the tokens of a text, given as numbers, through every block, with
  their keys and their values in a bounded cache that the caller lends. The length of
  the row states the context, is known before the first token and never grows; a full
  cache refuses the next token with `ContextFull`, and nothing slides. BDD S02–S08;
  [page of the cache](docs/SESSION.md); [scope](icm/runs/s2-session/01-scope.md). The expected words of the small
  model come from a Python second writing that chains the mirrors of a block for two
  texts; on the real file, the scores of 12 tokens after the 28 blocks are within
  0.0002 of those that BitGPU keeps, the five highest in the same order. For the pinned
  model at context 512: 117,440,512 bytes for the cache, 8,192 for the state, 93,184
  for the working row, 606,676 for the scores. 44 deliberate faults in the Rust code,
  each caught; 32 in the scripts, 31 caught and one that changed nothing, whose control
  was given an edge and a test of it. CI green on `abd6c8a`: S02 to S07 on x86-64,
  native ARM64, WASM32 and Rust 1.81, with each table ([52021468471](https://github.com/jeremienunez/tacosGPU/actions/runs/52021468471), [52021588032](https://github.com/jeremienunez/tacosGPU/actions/runs/52021588032)); S08 on the
  real file on both architectures, with the same distances ([52021588039](https://github.com/jeremienunez/tacosGPU/actions/runs/52021588039)). Proposed as
  [pull request 27](https://github.com/jeremienunez/tacosGPU/pull/27) (#27). Evidence: [validation record](icm/runs/s2-session/03-validation.md). Left to the owner:
  three refusals that no test reaches; a cache knows two sizes of its model only; the
  memory plan does not add the rows of a text by itself.
- [x] Owner's review of [pull request 27](https://github.com/jeremienunez/tacosGPU/pull/27) (#27) at `e0be4d8`: one fault of the
  second priority, two optional remarks of the third. `cache_len` held the length of a
  row against what a count holds, and a row is at most `isize::MAX` bytes long: as
  WASM32 the pinned model had a length and no row for the 9,362 contexts from 9,363 to
  18,724. `advance` took a cache of a longer context than the weights were trained
  for. Two modules that the scripts of the records of BitGPU import were in neither
  list of paths of the workflow of the real model. Corrected on
  `correction/tg-005-session/pr-27`, tests first: the control of the review in
  `cache_len`, held by S03 for each of the 32,768 contexts of the pinned model; the
  control of the review in `advance`, with one step more in S05; both paths listed,
  held by [a test](https://github.com/jeremienunez/tacosGPU/blob/2397380a7cb3a5f6a29a5f41adbf32c1b5d34c57/scripts/tests/test_workflow_paths.py). 14 deliberate faults on the new lines, each caught, the
  seven of the row as WASM32 alone. Proposed as [pull request 28](https://github.com/jeremienunez/tacosGPU/pull/28) (#28), green on `ca2bf60`
  in runs [52026948801](https://github.com/jeremienunez/tacosGPU/actions/runs/52026948801) and [52026973571](https://github.com/jeremienunez/tacosGPU/actions/runs/52026973571), on the real file [52026973564](https://github.com/jeremienunez/tacosGPU/actions/runs/52026973564). Evidence:
  [validation record](icm/runs/s2-session/03-validation.md#review-of-pull-request-27-447316b-to-ca2bf60). Left to the owner: three other lengths, in slices
  that are merged, are held against `usize` alone (`block_working_len`,
  `Tokenizer::working_len`, `Q1Matrix::byte_len`); 18 files are still outside the lists
  of that workflow.
- [x] Correction merged into the feature branch as `c5b47c3` on the owner's word, on
  2026-12-27; the checks of pull request 27 passed again there ([52068740912](https://github.com/jeremienunez/tacosGPU/actions/runs/52068740912),
  [52068743700](https://github.com/jeremienunez/tacosGPU/actions/runs/52068743700), on the real file [52068743722](https://github.com/jeremienunez/tacosGPU/actions/runs/52068743722)), read and not replayed locally. The
  feature was then merged into `main` as `b84bf96`, on his word too, CI green there
  ([52069339470](https://github.com/jeremienunez/tacosGPU/actions/runs/52069339470), [52069339456](https://github.com/jeremienunez/tacosGPU/actions/runs/52069339456)).
- [x] <!-- eta:S2/text:3 --> Sixth slice: a text through the model. The messages of a conversation become
  the tokens of the pinned model, written as the chat template of its file writes
  them; the parts of a text are joined before the cut; the bytes of the tokens that
  come out become a text again, whole characters only. The four requests of the
  owner's study of 2026-12-26 to the consumer of the tokenizer are in it: the template
  alone writes the special tokens, and a marker that a person typed is text
  (`Markers::AsText`); the parts of a text that arrive apart are joined; a long piece
  is never cut to fit a row; every limit of capacity is reported. BDD X01–X10;
  [page of a text](docs/TEXT.md); [scope](icm/runs/s2-text/01-scope.md). The engine runs no template: it knows
  the one of the pinned model by its SHA-256 and writes its layout. Every expected
  token comes from llama.cpp at the pinned revision, which runs the template on 31
  conversations with a small vocabulary and 33 with the pinned file. On the real file,
  a conversation of two messages gives the 33 tokens of the reference run, and through
  the 28 blocks the highest score names `Blue`, then the end token: the whole answer
  that the reference run recorded. 72 deliberate faults in the Rust code, 71 caught and
  one that changes nothing; 45 in the scripts, 44 caught and one that changes nothing,
  with four cases added to the test of the script on the way. CI green on `6ab2487`:
  X01 to X09 on x86-64, native ARM64, WASM32 and Rust 1.81, with each table
  ([52083212208](https://github.com/jeremienunez/tacosGPU/actions/runs/52083212208), [52083339867](https://github.com/jeremienunez/tacosGPU/actions/runs/52083339867)); both records written again by llama.cpp on both
  architectures ([52083339744](https://github.com/jeremienunez/tacosGPU/actions/runs/52083339744)); X10 on the real file on both, with the same four scores
  ([52083339745](https://github.com/jeremienunez/tacosGPU/actions/runs/52083339745)). Proposed as [pull request 29](https://github.com/jeremienunez/tacosGPU/pull/29) (#29). Evidence:
  [validation record](icm/runs/s2-text/03-validation.md). Left to the owner: the layout typed by hand for one
  template; the six user-defined markers typed by a person are text, which llama.cpp
  does in neither of its ways; an earlier answer is text too; the bound of a
  conversation, held as WASM32 alone.
- [x] Owner's review of [pull request 29](https://github.com/jeremienunez/tacosGPU/pull/29) (#29), 2026-12-27: four remarks of the third
  priority. A vocabulary that also holds a marker `<|im_end|>\n` lost the end of each
  turn; where a count is 32 bits, `write` passed on a working row that no row can be;
  `reference_chat.py` took a file of the reference run that states the tokens of a
  conversation twice; `reference_chat_answer.py` did not find a program named
  `./reference_chat`. Corrected on `correction/tg-005-text/pr-29`, tests first: each
  marker of the template is written by its own token, and the roles and the new lines
  are read with no marker (X02, X04); that piece is refused with `SizeOverflow` (X06,
  as WASM32 alone); both controls of the scripts are held by seven cases more and by two
  runs from the folder of the program. 15 deliberate faults on the new lines, each
  caught. The new step of X06 made Node.js 22 stop in the `wasm-test` job on `1503071`:
  the tests now run with `--no-incremental-marking`. Proposed as [pull request 30](https://github.com/jeremienunez/tacosGPU/pull/30) (#30), green on
  `dd79aba` in runs [52090990961](https://github.com/jeremienunez/tacosGPU/actions/runs/52090990961) and [52090988857](https://github.com/jeremienunez/tacosGPU/actions/runs/52090988857), with llama.cpp [52090990972](https://github.com/jeremienunez/tacosGPU/actions/runs/52090990972), on
  the real file [52090991023](https://github.com/jeremienunez/tacosGPU/actions/runs/52090991023). Evidence:
  [validation record](icm/runs/s2-text/03-validation.md#review-of-pull-request-29). Left to the owner: the tokenizer used alone
  still names that working row; three scripts merged earlier run their program as it is
  named; what llama.cpp writes with a longer marker is in no record.
- [x] [#30](https://github.com/jeremienunez/tacosGPU/pull/30) landed in the text branch at
  `9f2b345`. [#29](https://github.com/jeremienunez/tacosGPU/pull/29) landed on main at
  `9feb411`. The [core](https://github.com/jeremienunez/tacosGPU/actions/runs/52093396046),
  [model](https://github.com/jeremienunez/tacosGPU/actions/runs/52093396132) and
  [reference](https://github.com/jeremienunez/tacosGPU/actions/runs/52093396108) jobs passed there.
- [x] <!-- eta:S2/greedy:3 --> [Greedy generation](docs/GENERATION.md) and alternating sessions (S01, S09–S12).
  [#31](https://github.com/jeremienunez/tacosGPU/pull/31) at `2d11072` and [#32](https://github.com/jeremienunez/tacosGPU/pull/32)
  at `09e09d4` passed the core and pinned-model checks on x86-64 and native ARM64.
  S01 and S09–S11 also passed on WASI. The serial command keeps the two model
  tests from loading the file concurrently. See [evidence](icm/runs/s2-sampler/03-validation.md).
- [x] [#32](https://github.com/jeremienunez/tacosGPU/pull/32) merged at `8443081`,
  then [#31](https://github.com/jeremienunez/tacosGPU/pull/31) reached `main` at
  `295fc9d`. All six [core jobs](https://github.com/jeremienunez/tacosGPU/actions/runs/52108020709)
  and both [model jobs](https://github.com/jeremienunez/tacosGPU/actions/runs/52108020731) passed there.

### TG-006 · Local CLI and reference generation

- [x] Document [generation from Rust](docs/RUST.md) and
  [verify the independent caller](icm/runs/s2-readme-rust/03-validation.md)
  against the CLI on Rust 1.81 with the pinned L03 control.
- [x] <!-- eta:S2/cli:3 --> [Implement the local CLI](icm/runs/s2-cli/02-implementation.md) and
  register its tests alongside the core in [#33](https://github.com/jeremienunez/tacosGPU/pull/33).
- [x] <!-- eta:S2/cli-checks:2 --> [L01–L05](features/cli.feature) passed on [Linux x86-64 and native
  ARM64](icm/runs/s2-cli/03-validation.md#native-linux-checks), including
  both reference continuations on pinned Bonsai.
- [x] <!-- eta:S2/f32-oracle:5 --> [S13 and S14](features/generation.feature) compare every logit of
  `even-numbers` and `chat-with-system` against an [independent scalar
  F32 computation](docs/LOGITS.md). The measured limits, finite scores,
  top choices and near-tie rules passed locally on Linux x86-64.
- [x] <!-- eta:S2/llama-difference:3 --> [Measure the difference from llama.cpp](docs/LOGITS.md#distance-from-llamacpp)
  over both full sequences. Its Q1_0 path rounds activations to 8 bits.
  The limits of 0.5 and 0.06 apply only to its own cross-architecture check.
- [x] [Model CI](https://github.com/jeremienunez/tacosGPU/actions/runs/52122370247)
  confirmed S13 on Linux x86-64 and native ARM64 at `83a947c`.
  [S14](https://github.com/jeremienunez/tacosGPU/actions/runs/52122370248)
  passed on both runners and WASI.
- [ ] <!-- eta:S2/physical-arm:3 --> Run [A01](features/roadmap.feature) on physical 4 GB ARM64 hardware.
  Stream up to 128 tokens or EOS with 512 slots. Record device and OS, model
  and build revisions, output IDs, stop reason, quality, peak RSS and throughput.
  The [OnePlus rehearsal](icm/runs/s2-generation/03-validation.md#physical-oneplus-rehearsal)
  verified a 4 GB process limit on a larger phone. The model skipped 58 despite
  agreement with all 128 F32 choices. Physical 4 GB validation remains open.

### Generation benchmarks

The [device matrix](docs/DEVICES.md) separates the CPU process, WASM
worker and browser GPU measurements. The exports are usable today.
The combined benchmark item below also requires the endurance run.

- [x] <!-- eta:S2/generation-bench:3 --> TG-007 — [measure cold and warm starts](icm/runs/s2-generation/03-validation.md#linux-protocol-checks),
  TTFT, prefill and steady decode. [GB01–04](features/benchmark.feature)
  use N−1 intervals, exclude EOS and leave short rates unavailable.
- [ ] <!-- eta:S2/benchmark-export:2 --> Export JSON and CSV with device, software versions, backend, model hash,
  context, prompt ID, output length, stop reason and peak memory. Record
  three warm-ups and five measured runs for comparisons. Keep a separate
  30-minute sustained run. Follow the [PO protocol](docs/PO.md).
  [Exports and comparison](icm/runs/s2-generation/03-validation.md) verified.
  The owner [stopped the sustained campaign](icm/runs/s2-endurance/03-validation.md)
  at 391 seconds. The 30-minute item remains open independently of development.
- [x] <!-- eta:S2/profile:3 --> Profile projections and attention on short and long inputs. Track
  memory by component and confirm that a short-input gain holds at larger
  contexts before tuning for ARM.
  The [Linux block-zero baseline](icm/runs/s2-profiling/03-validation.md)
  and [OnePlus measurements](icm/runs/s2-ramp/03-validation.md#independent-follow-up-on-the-same-phone)
  cover 32 and 512 visible tokens. The [matched four-row candidate](icm/runs/s3-arm-panels/03-validation.md)
  reduced first-block projection time at both lengths. The result is limited to this profile.

## Web MVP

### S3 · ARM and memory

- [ ] <!-- eta:S3/neon:5 --> TG-008 — benchmark NEON, prepacking and prefill tiling against the
  scalar path and llama.cpp on the same device (A02). Dispatch at runtime
  with a scalar fallback. Check numerical accuracy before reporting gains.
  Test the [16 KiB LUT8 candidate](research/edge/RESULTS.fr.md) with caller-owned
  scratch, extreme-input fallback, CPU comparisons and row panels for the head.
  The [four-row experiment](docs/PANELS.md) and [full-model trial](icm/runs/s3-arm-generation/03-validation.md#completed-five-pairs-after-reconnect)
  include checked first-block and full generation results. Five measured
  four-thread pairs gave 2.32× median decode on one short input. Next
  compare longer inputs and a compatible llama.cpp baseline. A02 remains open.
  On the desk computer the [floors lab](research/magnitude/README.md) puts the
  four-row path at 4 to 7% of the memory line on one to four fast cores, and the
  LUT8 candidate at 17 to 26%. The same measure on the phone comes first.
  [Worker reuse](icm/runs/s3-thread-reuse/03-validation.md) increased
  median decode from 1.629 to 2.641 tok/s on the same short input.
  [#40](https://github.com/jeremienunez/tacosGPU/pull/40) delivered the lab.
  [Native integration](icm/runs/s3-arm-default/03-validation.md) gave
  2.656 tok/s on the OnePlus with automatic dispatch. Longer inputs, A02
  and a compatible llama.cpp comparison remain open.
- [x] <!-- eta:S3/arena:5 --> TG-009 — [native buffer admission](docs/MEMORY.md#native-buffer-budget),
  bounded session arena and contiguous F32 KV. [Linux and OnePlus checks](icm/runs/s3-session-memory/03-validation.md)
  covered ten scalar sessions each at 512 and 2,048, one byte short,
  cancellation in both phases, helper teardown and fresh restart.

### S4 · Offline web demo

- [ ] <!-- eta:S4/wasm-worker:5 --> TG-010 — run WASM SIMD in a worker with a typed JS/TS API, local GGUF
  import, scalar fallback and streaming. Cut the network after loading and
  verify generation, cancellation and restart (W01, W04, W05).
  [Worker preparation](docs/WEB.md) passed a [local desktop Chrome trial](icm/runs/s4-wasm-worker/03-validation.md#browser)
  without WebGPU. [Chrome on the OnePlus](icm/runs/s4-mobile-generation/03-validation.md)
  matched the native 128 IDs on nine requests. Mobile offline, cancellation
  and restart checks remain open.
  [PR #43 linker correction](icm/runs/s4-worker-imports/03-validation.md)
  covers the two host callbacks on Rust 1.100.1 and 1.93.1.
  [Standalone HTML](docs/WEB.md#open-a-single-html-file) also passed the
  [offline desktop checks](icm/runs/s5-standalone-html/03-validation.md).
  The [home page](docs/WEB.md#home-page) adds a chat and its live figures.
  Its [checks](icm/runs/s4-home-page-composition/03-validation.md) cover
  W10 to W21, then [W22 to W24](icm/runs/s4-home-page-wall/03-validation.md) for
  the wall, the loader and the typefaces, and [W25 to W28](icm/runs/s4-home-page-box/03-validation.md)
  for the chat box and [W29](icm/runs/s4-home-page-again/03-validation.md) for
  Copy and Try again, on Node or desktop Chrome, without a graphics card.
  [W30](icm/runs/s4-home-page-online/03-validation.md) puts it online on GitHub Pages.
  [W105 to W107](icm/runs/s4-home-page-models/03-validation.md)
  list the five files with what runs each one today, take their figures from the records of
  the files, and let an answer run to the end of the context. On the graphics card of a computer the page
  [opens the 2B, the 4B and the 9B](icm/runs/s7-site-hybrids/03-validation.md) too, at the context of
  their file and with their thinking. Open: these three on a phone;
  [the 27B on a computer](icm/runs/s7-site-hybrids/03-validation.md#the-27b-on-a-computer), written on
  `feature/tg-013-site-27b` and never opened in a browser; the web module counts the tokens of a text without generating, so that the chat
  knows what a question takes before it asks. Today it expects it from the exchanges before.
- [x] <!-- eta:S4/web-metrics:2 --> Show the active backend, generated tokens, first-token latency and
  decode tok/s below the reply. Keep the UI responsive. Show a dash until
  a rate exists. Label estimated memory separately from measured values.
- [x] <!-- eta:S4/web-bench:3 --> Add an optional local benchmark view with prefill speed, context used,
  a throughput chart and JSON/CSV export. Keep prompts private and telemetry
  off by default. Measure compressed bundle size.
  [Local report](docs/WEB.md#local-performance-report) and
  [offline checks](icm/runs/s4-web-benchmark/03-validation.md) cover
  both items on the standalone page. Mobile checks remain separate.

### S5 · GPU execution

- [ ] <!-- eta:S5/gpu:8 --> TG-011 — implement bounded WebGPU uploads and WGSL kernels. Test
  limited adapters without optional features, device loss, buffer limits
  and WASM recovery (W02, W05). Check both paths against the reference.
  [One Q1_0 projection](docs/WEBGPU.md) passed [desktop Chrome checks](icm/runs/s5-webgpu-projection/03-validation.md)
  on NVIDIA and SwiftShader, including replay after induced loss.
  [Resident worker](docs/WEBGPU_GENERATION.md) ran full greedy requests
  on [NVIDIA and Intel](icm/runs/s5-resident-decode/03-validation.md).
  [OnePlus WebGPU](icm/runs/s6-adreno/03-validation.md) covers one
  physical Qualcomm adapter. Broader accuracy, constrained devices and
  endurance remain open.

### S6 · MVP decision

- [ ] <!-- eta:S6/mvp-comparison:5 --> TG-012 — compare with BitGPU using matched model, device, prompt,
  cache precision, context, sampling and quality (W03). Publish results
  and limitations, including regressions. Package the demo, SDK and docs.
  [128-input desktop pairs](icm/runs/s6-long-input/03-validation.md) add
  evidence on both GPUs. The [INT8 lab](research/prefill/README.md)
  reduced TTFT and improved decode on the [two tested adapters](icm/runs/s6-prefill-lab/03-validation.md).
  The [four-lane experiment](research/prefill/ADRENO.fr.md) also has
  [paired Android evidence](icm/runs/s6-adreno/03-validation.md).
  [Decode experiments](research/prefill/DECODE.fr.md) and
  [three-device comparisons](icm/runs/s6-gpu-variants/03-validation.md)
  found no consistent incremental win. Keep both switches off.
  [Attention profiling and full output rows](icm/runs/s6-attention-profile/03-validation.md)
  cover 13 plain prompts and 128 + 128 and 384 + 128 generation.
  [Adaptive dispatch](icm/runs/s6-adaptive-attention/03-validation.md)
  matched the original at the switch and on both native traces. The
  481-position switch lagged fixed sharing with one Intel worker on
  long input. Test earlier thresholds on held-out lengths, multi-step
  logits and a wider corpus before any default change.
  [Per-device calibration](icm/runs/s6-device-calibration/03-validation.md)
  matched the native traces on Adreno, Intel and RTX. Only two long
  Intel sessions used shared steps. The [single-worker test](icm/runs/s6-calibration-impact/03-validation.md)
  isolates the switch on Intel at 384 + 128. [Separate startup trials](research/prefill/profile/impact-startup.csv)
  favor the fixed alternatives on that input. Test earlier sharing
  on held-out lengths before considering a default change.
  [Three-way comparison](icm/runs/s6-permanent-kv/03-validation.md)
  found a small slowdown on RTX and a small gain on Adreno relative
  to the baseline. Verify these effects in one resident worker.
  [Multi-prompt family policy](icm/runs/s6-architecture-policy/03-validation.md)
  confirmed the Intel benefit but did not replicate the Adreno gain.
  [Ordered RTX projections](icm/runs/s6-rtx-projections/03-validation.md)
  recovered all five native traces on the tested laptop in
  [#58](https://github.com/jeremienunez/tacosGPU/pull/58). The optional
  build matched 210/210 replays. The four equal-output traces gave
  +0.17% paired decode over the old build in separate workers. Test
  held-out inputs and other drivers before changing defaults.
  The full comparison and release gates remain open.
- [ ] <!-- eta:S6/mvp-gate:5 --> Verify offline use, cancellation, correctness, memory and 30-minute
  stability on real ARM hardware and in a browser before release (G4).
- [ ] **Optional experiment.** On a OnePlus 15, test whether WebGPU sustains
  50–60 decode tok/s with Bonsai Q1_0 at context 512. Compare with WASM
  on the same device. Record the browser, prompt length, actual output
  length and rate over time. This hypothesis is outside the release criteria.
  [Short Android trials](research/prefill/oneplus.csv) include two
  windows per response. They do not establish sustained performance.
  The [previous WASM trial](icm/runs/s4-mobile-generation/03-validation.md)
  had a different power setting. Repeat both under matched conditions.

## Mobile beta and production

- [ ] **S7 · TG-013** — validate the hybrid Qwen3.5 model and ternary weights.
  Compare recurrence, convolution and attention separately for
  [Ternary-Bonsai-2 2B](features/roadmap.feature) (H01). The larger
  [desktop importer experiment](research/scaling/README.md) uses
  BitGPU for computation and cannot close this item.
  Local on `feature/tg-013-hybrid-engine`: the core reads and computes the
  four pinned files on the processor, and `tacosgpu --model`
  [generates with them](docs/CLI.md#hybrid-files). Each block of the 2B file,
  attention and recurrent, is held alone to
  [recorded values](docs/HYBRID.md#what-was-measured). H01 is not counted as met:
  that is the owner's decision
  ([record](icm/runs/s7-hybrid-core/02-implementation.md)). [Their conversation, with the
  thinking apart](icm/runs/s7-hybrid-conversation/03-validation.md), is in the core and in the web
  module, and [on the command line](docs/CLI.md#hold-a-conversation-of-several-turns) (L20, W138).
  The review of [#68](https://github.com/jeremienunez/tacosGPU/pull/68) asked for
  nine corrections before the merge. They are on
  `correction/tg-013-hybrid-engine/pr-68`, to merge into the feature
  ([record](icm/runs/s7-hybrid-core/04-delivery.md#correction-of-pull-request-68)).
  The list of files of the front page still has to tell the four new files from the
  1.7B file of the browser and from the lab.
- [ ] **S8 · TG-014** — check persistent model storage, resume, deletion and
  integrity. Run Android natively on two devices, including a 4–6 GB phone.
  Test backgrounding and cancellation, then compare heat, memory and
  sustained throughput over 30 minutes with the Eco profile (T01, T02).
- [ ] **S9 · TG-015** — test session reuse and paged Q8 KV cache against
  contiguous storage (K01). Compare Q8 groups of 16 and 8 against FP16 on
  independent prompts. Measure page overhead, dequantization, outlier errors
  and sustained throughput before the beta decision.
  The [HorizonKV study](research/horizonkv/RESULTS.fr.md) proposes the page of 16
  positions as the unit of rounding, of saving and of upload, one scale per channel
  and per page, and a prompt prefilled on exact values. Its probe keeps that scale on 8 bits
  and refuses every form on 3, 4 or 6 bits, at 512 positions. The
  [threshold study](icm/runs/s7-kv-threshold/01-scope.md) decides at 8,192 positions.
  Done on the processor: [the setting `kv-format`](icm/runs/s7-kv-16-bits/03-validation.md), 32 or 16
  bits, and pages of 4 (`h4`) or of 2 (`h2`). On a graphics card, `h4` and `h2` for the
  hybrid files. The page asks for `h4`. Open: the trial
  of 16 bits (K1, K2); the quality of `h2`; the line of `h4` in the tree of conjectures.
  The [bit-plane study](research/kv-bit-planes/HYBRIDES.fr.md) judged compressed caches on the 9B: the owner kept
  4 bits as the comfortable mode and 2 bits as the aggressive one. Both remain to be judged at 262,144 positions.
- [ ] **S10+ · TG-016** — evaluate iOS, Vulkan, Metal, NPU and INT4 separately
  on supported hardware. Before exposing concurrent sessions, test shared
  weights, admission limits and isolation of prompts and caches (US-18).
- [ ] **Production review** — publish the tested device matrix, supported
  model revisions, memory limits, failure recovery and remaining issues.
  Make a release decision for each platform based on device results.

### Mobile scaling experiments

These are follow-ups to TG-012 and TG-013,
outside the weighted MVP. Keep the 2B hybrid validation in H01.
Use the [benchmark protocol](docs/PO.md#8-protocole-de-benchmarks)
and separate TacosGPU results from reference-engine results.

**Recorded on desktop.** The [RTX study](research/scaling/README.md)
checks file identities, import behavior, short timings and task scores.
Both WebGPU loaders returned identical IDs and stops on 56 requests
per model. BitGPU executed the hybrid layers. No mobile
throughput or TacosGPU hybrid support follows from this result.

**Recorded on the phone.** The [OnePlus record](research/hybrid/ONEPLUS.md)
has one complete session per model in Chrome/WebGPU: 39.10 tok/s for
4B and 17.66 tok/s for 9B, with the desktop IDs on every call. BitGPU
executed the hybrid layers and the input IDs were prepared on the host.
Phone tokenization, chat templates, a native backend and llama.cpp on
the same phone remain open, so the first item below stays unchecked.

- [ ] **OnePlus 15 · 4B then 9B.** Verify the [pinned GGUF files](research/scaling/models.sha256),
  tokenizer and chat template on the phone for [Ternary Bonsai 2 4B](https://huggingface.co/prism-ml/Ternary-Bonsai-2-4B-gguf)
  and [9B](https://huggingface.co/prism-ml/Ternary-Bonsai-2-9B-gguf).
  Check available shared memory and per-buffer limits before loading
  PTQ1_0. Validate hybrid layers and output IDs, then run each
  model separately in Android Chrome/WebGPU and on a native backend where
  supported. Start at context 512 with 128 generated tokens or EOS.
  Compare BitGPU and llama.cpp on the same phone where compatible.
- [ ] **Mobile stretch goal · [Ternary Bonsai 2.5 27B](https://huggingface.co/prism-ml/Ternary-Bonsai-2.5-27B-GGUF).**
  Budget weights, KV and recurrent state, scratch, upload copies and
  runtime overhead against available shared memory and per-buffer limits.
  Record a safe refusal if it cannot fit. Otherwise verify a first token,
  then a complete local response and a follow-up turn. Compare resident
  execution with layer offloading when feasible. The desktop importer
  tracked a 7.41 GiB buffer peak before browser and driver overhead.
  Measure on Android independently.
- [ ] **Real conversations.** Replay anonymized, licensed multi-turn
  dialogues in French and English. Extend the four desktop dialogue
  histories with unseen turns. Test follow-up questions, corrections
  and recall of earlier constraints. Compare full history replay with
  session reuse at increasing context lengths. Report per-turn latency,
  context usage, truncation and answer quality.
- [ ] **Reasoning and cognition.** Freeze held-out cases for arithmetic,
  logic, working memory and instruction following. Define the expected
  answer and scoring rule before running. Separate direct arithmetic
  from worked-answer prompts at the same token budget. Report accuracy per task,
  invalid answers, timeouts and load failures. Keep quality scores
  separate from exact token agreement and tokens per second.
- [ ] **After V1 · Mixture of experts (MoE) on mobile.** Select a model
  with documented routing. Record total and active parameters and top-k
  experts per token. Compare all-resident inference where possible with
  CPU/GPU expert offloading and a bounded cache backed by local storage.
  Verify routing and output fidelity. Measure cache hit rate, bytes moved,
  I/O stalls, peak shared memory and p95 inter-token latency.

For each supported configuration, export JSON/CSV with cold and warm
load, TTFT, prefill and decode rates, total time, memory, temperature
and throttling. Count shared allocations once. Record unsupported
formats and out-of-memory failures. Run sustained 30-minute tests
separately after the short checks pass.

## Updating this backlog

Take the highest unblocked task; read its PO and BDD requirements; scope a run
using [ICM](icm/CONTEXT.md). Work on a `feature/<task-id>-<feature-name>` branch and
follow the [correction cycle](CONTRIBUTING.md) when a pull request is refused, and its file layout rule. Check a box only when its acceptance evidence is linked
in the agent [changelog](CHANGELOG.md). Record a blocker rather than declaring
a feature complete. Do not equate synthetic benchmarks with model throughput.
