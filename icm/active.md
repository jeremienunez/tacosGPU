# Active work item

run_id: s7-site-hybrids

- TG-013 · [Sixteen lanes for the hybrids, and the signs of a formula](runs/s7-site-hybrids/03-validation.md#the-9b-on-my-phone-in-4-bits)
  on `feature/tg-013-hybrid-lanes`, from `main` at `ab0a92dd`. Next: the 9B on a phone, once it is online.

- TG-013 · [The cache of a hybrid in 4 bits, in the chat](runs/s7-site-hybrids/01-scope.md#the-cache-of-a-hybrid-in-4-bits)
  on `feature/tg-013-site-h4`, from the item below: the four hybrids answer in `h4`. Next: a phone, once it is online.

- TG-015 · [The KV cache in 4 and in 2 bits on a card](runs/s7-kv-16-bits/01-scope.md#third-slice-the-same-pages-on-a-graphics-card)
  on `feature/tg-015-kv-card`, from the item of the drawer: N16 passes on the RTX. Next: the page in `h4`.

- TG-013 · [The 27B on a computer](runs/s7-site-hybrids/01-scope.md#the-27b-on-a-computer)
  on `feature/tg-013-site-27b`, from the item of the drawer: it answers in Chrome on the RTX. Next: its download by the page.

- TG-010 · [The hosted checks in a folder](runs/s4-hosted-checks/01-scope.md)
  on `feature/tg-010-ci-folder`, from the item of the drawer: every script passed. Next: its pull request.

- TG-012 · [Four lanes to a row](runs/s7-site-hybrids/01-scope.md#four-lanes-to-a-row)
  on `feature/tg-012-four-lanes`, from the item of the drawer: tested, its products exact on an Intel card. Next: a hybrid on a phone.

- TG-015 · [The KV cache in 4 and in 2 bits](runs/s7-kv-16-bits/03-validation.md#second-slice-pages-of-4-and-of-2-bits--2027-01-02)
  on `feature/tg-015-kv-pages`, joined to the item below: `h4` and `h2` on the processor.

- TG-013 · [The thought in a drawer](runs/s7-site-hybrids/01-scope.md#the-thought-in-a-drawer)
  on `feature/tg-013-site-drawer` from `7d60004`. Next: see it on a phone once it is online.

- TG-010 · [The README shows, the documentation tells](runs/s4-readme-short/02-implementation.md)
  on `feature/tg-010-readme-short` from `7d60004`, merged into the branch of the drawer.

- TG-010 · [The README says what runs today](runs/s4-readme-progress/02-implementation.md)
  in `main` at `7d60004` by pull request 105.

- TG-013 · [The chat reads a question by batches](runs/s7-site-hybrids/01-scope.md#a-prompt-read-by-batches)
  on `feature/tg-013-site-batches`, from `main` at `c3e2aea1`. The validation gate is open: no answer was
  compared on a real card. Next: the same question with and without batches.

- TG-013 · [The larger models offered on a phone](runs/s7-site-hybrids/01-scope.md#on-a-phone)
  in `main` at `c3e2aea1` by pull request 103: a phone follows the limits that the page reads, as a computer
  does. The owner saw the 9B answer on one. Next: the 2B and the 4B there.

- TG-013 · [Reading a prompt by batches](runs/s7-hybrid-engine/03-validation.md#reading-a-prompt-by-batches)
  in `main` at `9e0ee857` by pull request 101: a setting, `batch`, sends several known tokens of a
  prompt together. The validation gate is open: three proofs have not run in a browser.

- TG-015 · [The format of the keys and values](runs/s7-kv-16-bits/01-scope.md)
  in `main` at `9e0ee857` by pull request 101: a setting, `kv-format`, keeps the KV cache of a
  text in 32 bits or in 16, on the processor. The validation gate is passed; the trial that judges the
  format is not run. The pages of 4 and of 2 bits are the item above.

- TG-013 · [The same conversation on the command line](runs/s7-hybrid-conversation/03-validation.md#the-command-line)
  on `feature/tg-013-conversation-command`, from the two items below: `--turns` and `--think`, with the
  tokens of a page. The validation gate is passed. Next: the keys and values in 16 bits on a card.

- TG-013 · [The home page opens the 2B, the 4B and the 9B](runs/s7-site-hybrids/01-scope.md)
  on `feature/tg-013-site-hybrids`, from the item below: the menu opens them on the graphics card of a
  computer, at the context of their file and with their thinking, and the processor takes the memory of
  a text as it goes on. The validation gate is passed. Next: merge it, which puts the page online.

- TG-013 · [The conversation of the hybrid models](runs/s7-hybrid-conversation/01-scope.md)
  on `feature/tg-013-hybrid-conversation`: the core and the web module write the two templates of the
  hybrid files and give the thinking apart from the answer. The tokens are those of llama.cpp for the
  four files. The validation gate is passed.

- TG-013 · [The kernels that read a batch](runs/s7-hybrid-engine/03-validation.md#the-kernels-that-read-a-batch)
  in `main` at `04a41de` by pull request 97: the fourth slice, and the first of the reading
  of a prompt by batches. The kernels give the words of one token on two cards; no plan calls them yet. The
  validation gate is passed. Next: the plan of a batch, then what submits it.

- TG-013 · [A graphics card without a browser](runs/s7-native-gpu/01-scope.md)
  on `feature/tg-013-native-gpu`, from the item below: a setting, `backend`, says what computes the
  tokens, and the usual program refuses a card that it has not. Then, on
  `feature/tg-013-native-card`, the program that has one: the plan and the shaders of a page through
  Vulkan, held to the tokens of the processor and to those of the page. The validation gate is passed.
  Next: the formats of the keys and values.

- TG-013 · [The keys and values that follow a text](runs/s7-hybrid-engine/03-validation.md#the-keys-and-values-that-follow-a-text)
  on `feature/tg-013-kv-follows-text`, from the item below: the third slice. The card takes the
  places of a text as it goes on, and not those of the whole context at the opening. The proofs on
  an NVIDIA card, the real files at their whole context, the short trial of the bench and the hosted
  commands run here pass. The validation gate is passed. Next: the same plan followed by a native
  program on a card.

- TG-013 · [The same code follows the plan on a card](runs/s7-hybrid-engine/03-validation.md#the-kernels-and-the-page)
  in `main` at `426a1c7` by pull request 91: the second slice. The web module of a
  card follows the plan for every published file, and the plan written by hand is gone. The trials
  in Chrome, the proofs on an NVIDIA card, the short trial of the bench and the hosted commands run
  here pass. Left open and told in the pull request: two gaps of the 4B whose cause is not
  proved. Next: the keys and values that follow the text.

- TG-013 · [The plan of a model on a graphics card](runs/s7-hybrid-engine/03-validation.md)
  in `main` at `27a3447` by pull request 90, whose hosted checks passed: the first of three slices
  that bring a model of any size to a graphics card. From the file, the settings and the limits of
  the card, the engine counts every buffer, every kernel, every call and every limit to ask for,
  before anything is created. No kernel belongs to a model. Nothing in the repository runs the plan
  yet; a program kept outside it ran the real 2B, 4B and 9B files and the 1.7B on a card, with the
  tokens of their references. The validation gate is passed. Next: the code that follows the plan
  on a card, and the page that uses it.

- TG-013 · [The web module answers from the file](runs/s7-file-capacities/03-validation.md)
  in `main` at `6b6651d` by pull request 87, whose hosted checks passed, on `main` too: the next
  slice of the values read in the file. The module takes the context that the file declares and
  goes to the end of the text or of that context; it asks its caller for what no file says. The
  places of the directory and the longest token are counted in the file. The home page of #81 is in
  it, and its chat follows the three ends of a generation. Next: the plan of the graphics card
  counted from the file, for any context.

- TG-013 · [The model file gives the context and the generation](runs/s7-default-config/03-validation.md)
  in `main` at `d155e53` by pull request 84, whose hosted checks passed: the next slice of the
  values read in the file. The command line takes the context that the file declares, and generates
  to the end of the text or of that context. Its other defaults stand in one file, and the memory
  of a context is taken as the text fills it. Checked on the desk computer, with the real files.

- TG-015 · [The format of the KV cache](runs/s7-kv-16-bits/03-validation.md) on
  `feature/tg-015-kv-16-bits`. The setting `kv-format` keeps the keys and values in 32 bits, the
  default, or in 16, on the processor and for both families. The gate of its validation waits for
  the hosted checks. Next: the kernels of the graphics card read 16 bits.

- TG-015 · [The acceptable threshold of a KV cache](runs/s7-kv-threshold/03-validation.md)
  in `main` at `1b22fee` by pull request 82. The rule and eight conjectures are written
  before any shorter cache runs. At 512 positions, the probe of HorizonKV keeps one 8-bit scale for
  each channel and page, and refuses 3, 4 and 6 bits. An inspection of pull request 82 corrected the
  rule before its first run, on `correction/tg-015-kv-threshold/pr-82` from `17d7a85`. Next: the
  control, what the 8-bit activations and the 16-bit cache move, then the eleven caches on the four
  files.

- TG-017 · [Integrity of the tree inputs](runs/s7-conjecture-inputs/01-scope.md).
  Follow-up to #79 on `correction/tg-013-web-context/pr-73-04`, based on `047d0a6`.
  [Local checks](runs/s7-conjecture-inputs/03-validation.md) passed for all five cases.
  See [delivery](runs/s7-conjecture-inputs/04-delivery.md) for the correction and remaining review.

- TG-013 · [The web module takes its context when it is created](runs/s7-model-values/03-validation.md#the-web-module)
  on `feature/tg-013-web-context` from `495a934`, pull request 73: the second slice of the
  run. The context is given at creation, up to the length that the file declares, and nothing
  of ours bounds it. Its correction, `correction/tg-013-web-context/pr-73` from `4826abd`,
  removes the two defaults that the owner refused: the module writes no value, and the caller
  gives the context and the quota. Checked on the desk computer, in Chrome and on its NVIDIA
  card; pull request 74 passed its hosted checks. A second correction,
  `correction/tg-013-web-context/pr-73-02` from `8a4aad6`, answers a review: asked by name
  where it cannot serve, the WebGPU variant refuses another context before the processor
  stands in; pull request 75 passed its hosted checks. Both are merged into the feature on
  the owner's word, as `5f64121` and `9a84033`, and pull request 73 passed its 17 hosted
  checks again on the result. Its validation gate is passed, and it is in `main` at `6ac0dc3`.
  The rest of the review is covered by #76, #77, #78 and #79 on the feature.
  The follow-up on the tree is recorded above.

- TG-013 · [The page takes no more of a request than its context can hold](runs/s7-request-capacity/03-validation.md)
  on `correction/tg-013-web-context/pr-73-03` from `41a9091`, merged into the feature as `01cce46`
  by pull request 76.

- TG-013 · [The command line judges a budget before it opens the model](runs/s7-budget-before-opening/03-validation.md)
  on `correction/tg-013-competitor-baseline/pr-72-02` from `495a934`, merged into the feature as
  `4fbbe79` by pull request 77. Next: the default configuration of the command line.

- TG-013 · [The command line reads the values of the model in its file](runs/s7-model-values/03-validation.md):
  the first slice of the run, in `main` at `495a934` by pull request 72, whose 22 hosted
  checks passed, ARM64 included. The context bound of the 1.7B is the length that its file
  declares, and `--set NAME=VALUE` gives any setting. Open: L19, a generation past 2,048
  positions compared with the reference, on a GPU path.

- TG-013 · [The other engines in the bench](runs/s7-competitor-baseline/03-validation.md)
  in `main` by pull request 72. Five other
  engines, our engine as it is today and the laboratory witness answer a short trial on the
  desk computer and on a OnePlus 15, each on the backend asked. Its validation gate is failed:
  no campaign has run to its end, the owner stopped the first one. The findings of the review
  of 2026-12-31 are corrected on `correction/tg-013-competitor-baseline/pr-72`, merged into the
  feature as `4e94aa3` by pull request 78. Its second slice, in `main` at `bd36ea4` by pull
  request 83, gives the campaign its
  [points of load and its rules](runs/s7-competitor-baseline/02-implementation.md#second-slice--the-points-of-load-and-the-rules-of-a-campaign).
  Next: check the removal on the real phone, make its short trials again, then run the campaign.

- TG-017 · [The tree of conjectures as a check of the repository](runs/s7-conjecture-tree/03-validation.md)
  in `main` by pull request 72, which carried `feature/tg-017-conjecture-tree`; its 22 hosted
  checks passed, and the gate of its record is passed.
  [What a verdict may rest on](runs/s7-conjecture-evidence/03-validation.md) is corrected on
  `correction/tg-013-competitor-baseline/pr-72-03`, pull request 79.
  Next: the owner ranks the tests that the tree leaves open.

- TG-010 · [What the home page says of the models, of memory and of generation](runs/s4-home-page-models/04-delivery.md)
  in `main` at `53e5d4c` by [#81](https://github.com/jeremienunez/tacosGPU/pull/81), whose
  hosted checks passed. The five files with what runs each one today, figures taken from the
  records of the files, answers that run to the end of the context, seen in Chrome on the processor
  and on a graphics card. Next: the chat takes the context of the open file, once the kernels
  hold it.

- TG-010 · [Sizes of the figures](runs/s4-home-page-sizes/01-scope.md)
  on `feature/tg-010-figures` from `bc3056c`, in `main` at `2397380` by
  [#71](https://github.com/jeremienunez/tacosGPU/pull/71).

- TG-010 · [A README that follows the repository](runs/s4-living-readme/03-validation.md)
  on `feature/tg-010-living-readme` from `bc3056c`, for
  [#70](https://github.com/jeremienunez/tacosGPU/pull/70).

- TG-013 · [Correction of the review of #68](runs/s7-hybrid-core/04-delivery.md#correction-of-pull-request-68)
  on `correction/tg-013-hybrid-engine/pr-68` from `1fd8c36`, for
  [#68](https://github.com/jeremienunez/tacosGPU/pull/68).

- TG-013 · [Ternary weights and hybrid graph](runs/s7-hybrid-core/04-delivery.md)
  on `feature/tg-013-hybrid-engine` from the closed lab branch, rebased on `main` at
  `bc3056c`. Scope first written on `feature/tg-013-hybrid-model` at `6d4ab4f`.
  In `main` at `1db99c9` by [#68](https://github.com/jeremienunez/tacosGPU/pull/68).

- TG-013 · [Streaming hybrid import](runs/s7-hybrid-mobile/04-delivery.md)
  on `feature/tg-013-hybrid-mobile` from `67e9164`, rebased on `826ec83`.
  [OnePlus sessions](../research/hybrid/ONEPLUS.md) recorded. Local only.

- TG-010 · [Banners of the README](runs/s4-readme-banners/03-validation.md)
  on `feature/tg-010-page-finish` from `f8136d5`, for
  [#67](https://github.com/jeremienunez/tacosGPU/pull/67).

- TG-010 · [Clear chat and its full screen](runs/s4-home-page-chat/03-validation.md)
  on `feature/tg-010-page-finish` from `b7fbd9d`, for
  [#67](https://github.com/jeremienunez/tacosGPU/pull/67).

- TG-010 · [Defects of the page online](runs/s4-home-page-finish/01-scope.md)
  on `feature/tg-010-page-finish` from `3cd56b0`.

- TG-010 · [Page online](runs/s4-home-page-online/04-delivery.md)
  on `feature/tg-010-pages` from `b219b07`.

- TG-010 · [Try again after a stop](runs/s4-home-page-again/04-delivery.md)
  on `correction/tg-010-home-page/pr-63` from `c1b1746`, for
  [#63](https://github.com/jeremienunez/tacosGPU/pull/63).

- TG-010 · [Copy and Try again](runs/s4-home-page-acts/04-delivery.md)
  on `correction/tg-010-home-page/pr-63` from `c231dee`, for
  [#63](https://github.com/jeremienunez/tacosGPU/pull/63).

- TG-010 · [Chat box](runs/s4-home-page-box/04-delivery.md)
  on `correction/tg-010-home-page/pr-63` from `053d40d`, for
  [#63](https://github.com/jeremienunez/tacosGPU/pull/63).

- TG-010 · [Wall, loader and typefaces](runs/s4-home-page-wall/04-delivery.md)
  on `correction/tg-010-home-page/pr-63` from `5ce834c`, for
  [#63](https://github.com/jeremienunez/tacosGPU/pull/63).

- TG-010 · [Home page composition](runs/s4-home-page-composition/04-delivery.md)
  on `correction/tg-010-home-page/pr-63` from `42b9658`, for
  [#63](https://github.com/jeremienunez/tacosGPU/pull/63).

- TG-010 · [Home page correction](runs/s4-home-page-review/04-delivery.md)
  on `correction/tg-010-home-page/pr-63` from `7d03fe1`, for
  [#63](https://github.com/jeremienunez/tacosGPU/pull/63).

- TG-010 · [Home page with the engine](runs/s4-home-page/04-delivery.md)
  on `feature/tg-010-home-page` from `b409348`, with
  [#62](https://github.com/jeremienunez/tacosGPU/pull/62) merged in.

- TG-006 · [Rust quick start and README](runs/s2-readme-rust/04-delivery.md)
  on `feature/tg-006-readme-rust` from `b409348` after
  [#61](https://github.com/jeremienunez/tacosGPU/pull/61).

- TG-002 · [S0 memory policy and reference](runs/s0-device-baseline/04-delivery.md)
  on `feature/tg-002-device-baseline` at `7f1e5fe`, merged through
  [#61](https://github.com/jeremienunez/tacosGPU/pull/61) at `b409348`.

- TG-012 · [Evidence and mobile roadmap](runs/s6-roadmap-update/04-delivery.md)
  on `feature/tg-012-roadmap` at `832a5bc`, merged through
  [#60](https://github.com/jeremienunez/tacosGPU/pull/60) at `7137e70`.

- TG-003 · [Community guidelines](runs/s0-community/04-delivery.md)
  on `feature/tg-003-community` at `4e38bd3`, merged through
  [#59](https://github.com/jeremienunez/tacosGPU/pull/59) at `423f39e`.

- TG-012 · [Mobile scaling backlog](runs/s6-scale-evaluation/04-delivery.md)
  on `feature/tg-012-scale-evaluation` at `67e9164`, incorporated into
  the roadmap branch at `9296ecc`.

- TG-012 · [Ordered RTX projections](runs/s6-rtx-projections/04-delivery.md)
  on `feature/tg-012-rtx-projections` at `c41fe7b`, merged through
  [#58](https://github.com/jeremienunez/tacosGPU/pull/58) at `1886705`
  after [#56](https://github.com/jeremienunez/tacosGPU/pull/56) and #57.

- TG-002 · [MIT licensing](runs/s0-mit-license/04-delivery.md)
  on `feature/tg-002-mit-license` at `0d253e6`, merged into `main`
  through [#57](https://github.com/jeremienunez/tacosGPU/pull/57) at `38a857f`.

- TG-012 · [Architecture policy](runs/s6-architecture-policy/04-delivery.md)
  on `feature/tg-012-architecture-policy` from `acdb045`, including
  [#55](https://github.com/jeremienunez/tacosGPU/pull/55) at `7ac5614`,
  merged into `main` at `fad0d63`.

- TG-012 · [Permanent KV comparison](runs/s6-permanent-kv/04-delivery.md)
  on `feature/tg-012-permanent-kv-comparison` from the Intel review
  [#54](https://github.com/jeremienunez/tacosGPU/pull/54) at `e6af753`,
  merged into `main` at `5a60b0e`.

- TG-012 · [Calibration impact](runs/s6-calibration-impact/04-delivery.md)
  on `feature/tg-012-calibration-impact` from `523128b`.

- TG-012 · [Device calibration](runs/s6-device-calibration/04-delivery.md)
  on `feature/tg-012-device-calibration` from `2a90035`, merged as
  [#53](https://github.com/jeremienunez/tacosGPU/pull/53) at `28586c9`.
  [#51](https://github.com/jeremienunez/tacosGPU/pull/51) merged at
  `d27a32a`, then [#52](https://github.com/jeremienunez/tacosGPU/pull/52)
  at `ba44bf5`.

- TG-012 · [Adaptive attention](runs/s6-adaptive-attention/04-delivery.md)
  on `feature/tg-012-adaptive-attention` from the profiling tip
  `90ec084`.

- TG-012 · [Attention diagnostics](runs/s6-attention-profile/04-delivery.md)
  on `feature/tg-012-intel-attention` from the merge of
  [#50](https://github.com/jeremienunez/tacosGPU/pull/50) at `4e6a6a6`.

- TG-012 · [GPU fusion and paired query heads](runs/s6-gpu-variants/04-delivery.md)
  on `feature/tg-012-gpu-variants` from `33fa323`. The [three prerequisite
  reviews](runs/s6-gpu-variants/04-delivery.md) reached `main` at `3679648`.

- TG-012 · [OnePlus WebGPU measurement](runs/s6-adreno/04-delivery.md)
  on `feature/tg-012-adreno-validation` from `6a321d6`.

- TG-012 · [Desktop INT8 experiments](runs/s6-prefill-lab/04-delivery.md)
  on `feature/tg-012-webgpu-prefill` from `11034ed`.

- TG-012 · [Longer paired input](runs/s6-long-input/04-delivery.md)
  on `feature/tg-012-web-benchmark` after `be119b6`.

- TG-012 · [Local web benchmark](runs/s4-web-benchmark/04-delivery.md)
  on `feature/tg-012-web-benchmark` from `3a8ac98`.
  [#45](https://github.com/jeremienunez/tacosGPU/pull/45) merged at `2098043`,
  then [#46](https://github.com/jeremienunez/tacosGPU/pull/46) at `3a8ac98`.

- TG-011 · [Standalone HTML](runs/s5-standalone-html/04-delivery.md) for the resident decoder.

- TG-011 · [Resident decoder](runs/s5-resident-decode/04-delivery.md) on the generation branch.

- TG-011 · [Greedy Bonsai with WebGPU projections](runs/s5-webgpu-generation/04-delivery.md)
  on `feature/tg-011-webgpu-generation` from `72349a5`.

- TG-011 · [Bounded Q1_0 WebGPU projection](runs/s5-webgpu-projection/04-delivery.md)
  on `feature/tg-011-webgpu` from the [#42 merge](https://github.com/jeremienunez/tacosGPU/pull/42)
  at `6377911`. Integrated with main after [#43](https://github.com/jeremienunez/tacosGPU/pull/43) at `8f09fe5`.

- TG-010 · [WASM import correction](runs/s4-worker-imports/04-delivery.md) for
  [#43](https://github.com/jeremienunez/tacosGPU/pull/43), from `7b04139`.

- TG-010 · [Chrome on the OnePlus](runs/s4-mobile-generation/04-delivery.md)
  measures the existing SIMD worker on `feature/tg-010-wasm-worker`.

- TG-010 · [WASM worker preparation](runs/s4-wasm-worker/04-delivery.md)
  on `feature/tg-010-wasm-worker` from the [#41 merge](https://github.com/jeremienunez/tacosGPU/pull/41)
  at `54329cd`.

- TG-009 · [Session memory](runs/s3-session-memory/04-delivery.md)
  merged through [#42](https://github.com/jeremienunez/tacosGPU/pull/42) at `6377911`.

- TG-008 · [Default native generation](runs/s3-arm-default/04-delivery.md)
  merged through [#41](https://github.com/jeremienunez/tacosGPU/pull/41) at `54329cd`.

- TG-008 · [Reuse projection threads](runs/s3-thread-reuse/04-delivery.md)
  merged via [#40](https://github.com/jeremienunez/tacosGPU/pull/40)
  at `5fccffa`. The original measurements used the isolated lab.

- TG-008 · [Full-model comparison](runs/s3-arm-generation/01-scope.md)
  merged through [#39](https://github.com/jeremienunez/tacosGPU/pull/39) at `6da3194`.
  [Five measured pairs](runs/s3-arm-generation/04-delivery.md) completed
  after reconnecting the OnePlus. No change to automatic dispatch.

- TG-008 · [Four-row Q1_0 projection](runs/s3-arm-panels/04-delivery.md)
  on `feature/tg-008-arm-projections` from the profiler tip `2373b9a` (#38).

- TG-007 / S2 · [First block profiling](runs/s2-profiling/04-delivery.md)
  on `feature/tg-007-profiling`. [#38](https://github.com/jeremienunez/tacosGPU/pull/38)
  merged into main at `ebb137a` with head `2373b9a`.

- TG-007 · [Short CPU and memory sweep](runs/s2-ramp/04-delivery.md)
  on `feature/tg-007-generation`. Parallel development of the first-block
  profiler reached `c14d22d` on local `feature/tg-007-profiling`.
- The owner replaced the [single-thread endurance trial](runs/s2-endurance/03-validation.md)
  with short CPU and memory trials. Endurance remains open independently.
- TG-007 / S2 · [Generation benchmark](runs/s2-generation/04-delivery.md)
  merged into main through [#37](https://github.com/jeremienunez/tacosGPU/pull/37)
  at `6150960`. [Branch checks](runs/s3-arm-panels/04-delivery.md#parent-branches)
  passed before and after the merge.
  [OnePlus and Linux results](runs/s2-generation/03-validation.md) include
  a capped rehearsal. A01 remains planned on physical 4 GB ARM64 hardware.
- [Roadmap publication](runs/s2-roadmap-eta/04-delivery.md) reached main via
  [#36](https://github.com/jeremienunez/tacosGPU/pull/36) at `5937a01`.
- TG-006 / S2 · [Full S12 logits](runs/s2-logits/04-delivery.md) reached
  `main` through [#35](https://github.com/jeremienunez/tacosGPU/pull/35) at `0664a46`.
  [S13 and S14](runs/s2-logits/03-validation.md#native-linux-checks)
  passed at `83a947c` on Linux x86-64 and native ARM64. Next, run
  [A01](../features/roadmap.feature) on a physical 4 GB ARM64 device.
- The [README and backlog](runs/s2-readme/04-delivery.md) reached `main`
  through [#34](https://github.com/jeremienunez/tacosGPU/pull/34) at `ac5414a`.
- [Local CPU CLI](runs/s2-cli/04-delivery.md) reached `main` through
  [#33](https://github.com/jeremienunez/tacosGPU/pull/33) at
  [70e3d5d](https://github.com/jeremienunez/tacosGPU/commit/70e3d5d577863ec8114ccbf280060a441ab1df0f).
  [Core checks](https://github.com/jeremienunez/tacosGPU/actions/runs/52114819704)
  and [Bonsai tests](https://github.com/jeremienunez/tacosGPU/actions/runs/52114819763)
  passed on the merge commit.
- Previous item [s2-sampler](runs/s2-sampler/04-delivery.md) reached `main`
  at [295fc9d](https://github.com/jeremienunez/tacosGPU/commit/295fc9d984672cc048d223a7177c5d311e874670)
  through [#31](https://github.com/jeremienunez/tacosGPU/pull/31) after
  [#32](https://github.com/jeremienunez/tacosGPU/pull/32) merged at `8443081`.
- Before it: [s2-text](runs/s2-text/04-delivery.md), merged into `main`
  at `9feb411` through [#29](https://github.com/jeremienunez/tacosGPU/pull/29)
  with [#30](https://github.com/jeremienunez/tacosGPU/pull/30) at `9f2b345`.
- Before it: TG-005 fifth slice, run [s2-session](runs/s2-session/04-delivery.md),
  merged into `main` as `b84bf96` through [pull request 27](https://github.com/jeremienunez/tacosGPU/pull/27) (#27),
  with its correction [pull request 28](https://github.com/jeremienunez/tacosGPU/pull/28) (#28).
- Before it: TG-005 fourth slice, run [s2-tokenizer](runs/s2-tokenizer/04-delivery.md),
  merged into `main` as `fbc3634` through [pull request 26](https://github.com/jeremienunez/tacosGPU/pull/26) (#26).
- Before it: TG-005 third slice, run [s2-block](runs/s2-block/04-delivery.md),
  merged into `main` as `c08c1ad` through [pull request 24](https://github.com/jeremienunez/tacosGPU/pull/24) (#24),
  with its correction [pull request 25](https://github.com/jeremienunez/tacosGPU/pull/25) (#25).
- Before it: TG-005 second slice, run [s2-model-weights](runs/s2-model-weights/04-delivery.md),
  merged into `main` as `3a43ec7` through [pull request 22](https://github.com/jeremienunez/tacosGPU/pull/22) (#22),
  with its correction [pull request 23](https://github.com/jeremienunez/tacosGPU/pull/23) (#23).
- Before it: TG-005 first slice, run [s2-model-configuration](runs/s2-model-configuration/04-delivery.md),
  merged into `main` as `0ca192e` through [pull request 20](https://github.com/jeremienunez/tacosGPU/pull/20),
  with its correction [pull request 21](https://github.com/jeremienunez/tacosGPU/pull/21) (#21).
- Before it: TG-004 third slice, run [s2-attention](runs/s2-attention/04-delivery.md),
  merged into `main` as `9c958b6` through [pull request 18](https://github.com/jeremienunez/tacosGPU/pull/18),
  with its correction [pull request 19](https://github.com/jeremienunez/tacosGPU/pull/19).
- Before it: TG-004 second slice, run [s2-embedding-rope](runs/s2-embedding-rope/04-delivery.md),
  merged into `main` as `a8f4606` through [pull request 16](https://github.com/jeremienunez/tacosGPU/pull/16),
  with its correction [pull request 17](https://github.com/jeremienunez/tacosGPU/pull/17).
- Before it: TG-004 first slice, run [s2-row-operators](runs/s2-row-operators/04-delivery.md),
  merged into `main` as `f041b0b` through [pull request 14](https://github.com/jeremienunez/tacosGPU/pull/14),
  with its correction [pull request 15](https://github.com/jeremienunez/tacosGPU/pull/15).
- Before it: TG-003 second slice, run [s0-edge-study-layout](runs/s0-edge-study-layout/04-delivery.md),
  merged into `main` as `6eb91b7` through [pull request 13](https://github.com/jeremienunez/tacosGPU/pull/13).
- Before it: TG-003 first slice, run [s0-toolchain-hygiene](runs/s0-toolchain-hygiene/04-delivery.md),
  merged into `main` as `6207280` through [pull request 12](https://github.com/jeremienunez/tacosGPU/pull/12).
- Before it: TG-002, run [s0-memory-accounting](runs/s0-memory-accounting/04-delivery.md),
  merged into `main` as `51a2846` through [pull request 10](https://github.com/jeremienunez/tacosGPU/pull/10),
  with its correction [pull request 11](https://github.com/jeremienunez/tacosGPU/pull/11).
- Before it: TG-002, run [s0-reference-run](runs/s0-reference-run/04-delivery.md),
  merged into `main` as `e032301` through [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7),
  with its corrections [pull request 8](https://github.com/jeremienunez/tacosGPU/pull/8) and [pull request 9](https://github.com/jeremienunez/tacosGPU/pull/9).
- Before it: TG-002, run [s0-pinned-model](runs/s0-pinned-model/04-delivery.md),
  merged into `main` as `eb73e04` through [pull request 5](https://github.com/jeremienunez/tacosGPU/pull/5),
  with its correction [pull request 6](https://github.com/jeremienunez/tacosGPU/pull/6).
- Before it: TG-001, run [s1-gguf-parser](runs/s1-gguf-parser/04-delivery.md),
  merged into `main` as `b95dacd` through [pull request 1](https://github.com/jeremienunez/tacosGPU/pull/1).

Derive stage status from the run's actual gate files, not from this pointer.
Next action: review the pull request of the plan, then follow the plan on a card, and from the page.
