# Context map — TacosGPU

Read this map before loading the entire repository. Navigate by task.

| Task | Authoritative context |
|---|---|
| S0 shared fixture, OnePlus medians and KV accounting | [OnePlus reference](research/baseline/README.md), [NFR-03](docs/MEMORY.md#nfr-03-and-the-kv-cache) |
| Current device results, limits and release evidence | [Device matrix](docs/DEVICES.md), [weighted progress](docs/ROADMAP_STATUS.md) |
| 4B, 9B, 27B and MoE research | [Mobile backlog](TODO.md#mobile-scaling-experiments), [external desktop observations](research/scaling/README.md), [timing samples](research/scaling/timings.csv) |
| Project license, third-party terms and distribution | [MIT](LICENSE), [notices](THIRD_PARTY_NOTICES), [licensing guide](docs/LICENSING.md) |
| Product scope, target hardware, metrics, references and sprint requirements | [docs/PO.md](docs/PO.md) |
| Current work, dependencies and next actions | [TODO.md](TODO.md), [icm/active.md](icm/active.md) |
| Previous agent handoff, decisions and test evidence | [CHANGELOG.md](CHANGELOG.md) |
| Engineering constraints and agent workflow | [AGENTS.md](AGENTS.md), [icm/CONTEXT.md](icm/CONTEXT.md) |
| Contributions, branch names, review and file layout | [Guide](CONTRIBUTING.md), [Code of Conduct](CODE_OF_CONDUCT.md), [issue form](.github/ISSUE_TEMPLATE/report.yml) |
| BDD status and mapping | [docs/BDD.md](docs/BDD.md), [features/](features/), [tests/](crates/tacosgpu-core/tests/) |
| Synthetic binary/ternary formats and kernels | [FORMAT.md](docs/FORMAT.md), [matrix/](crates/tacosgpu-core/src/matrix/), [quantization.feature](features/quantization.feature) |
| GGUF v3 directory: metadata, tensor ranges, limits, errors | [GGUF.md](docs/GGUF.md), [gguf/](crates/tacosgpu-core/src/gguf/), [gguf.feature](features/gguf.feature), [tests/gguf.rs](crates/tacosgpu-core/tests/gguf.rs) |
| Pinned real model: files, fingerprints, reference reader, what G01 checks | [MODEL.md](docs/MODEL.md), [model.feature](features/model.feature), [tests/model.rs](crates/tacosgpu-core/tests/model.rs), [reference manifest](fixtures/bonsai-1.7b/README.md), [workflow](.github/workflows/model.yml) |
| Reference run: what llama.cpp computes on the pinned model, prompts, tokens, logits, tolerance | [REFERENCE.md](docs/REFERENCE.md), [reference/](reference/), [prompts and recorded outputs](fixtures/bonsai-1.7b/README.md), [reference_outputs.py](scripts/reference_outputs.py), [workflow](.github/workflows/reference.yml) |
| Actual GGML Q1_0 payload | [q1.rs](crates/tacosgpu-core/src/q1.rs), [FORMAT.md](docs/FORMAT.md), [quantization.feature](features/quantization.feature) |
| Memory budgets and overflow; bytes that a model file fixes, figures of the pinned model | [MEMORY.md](docs/MEMORY.md), [memory/](crates/tacosgpu-core/src/memory/), [memory.feature](features/memory.feature), [tests/memory_model.rs](crates/tacosgpu-core/tests/memory_model.rs), [tests/model_memory.rs](crates/tacosgpu-core/tests/model_memory.rs), [recorded figures](fixtures/bonsai-1.7b/README.md) |
| Reference operators on one row of values: RMS normalization, gated activation, softmax, residual addition, square root, exponential | [OPERATORS.md](docs/OPERATORS.md), [operators/](crates/tacosgpu-core/src/operators/), [elementary/](crates/tacosgpu-core/src/elementary/), [operators.feature](features/operators.feature), [tests/operators.rs](crates/tacosgpu-core/tests/operators.rs), [expected words](fixtures/operators/README.md), [oracle](scripts/operator_oracle.py) |
| Embedding lookup and rotary positions (RoPE, YaRN): plan, table of a position, rotation, logarithm, sine, cosine | [POSITIONS.md](docs/POSITIONS.md), [positions/](crates/tacosgpu-core/src/positions/), [operators/](crates/tacosgpu-core/src/operators/), [elementary/](crates/tacosgpu-core/src/elementary/), [positions.feature](features/positions.feature), [tests/positions.rs](crates/tacosgpu-core/tests/positions.rs), [expected words](fixtures/positions/README.md), [oracle](scripts/position_oracle.py) |
| Grouped-query attention: shape of the heads, scale of the scores, shares of one head, attention of one token over the tokens that it sees | [ATTENTION.md](docs/ATTENTION.md), [attention/](crates/tacosgpu-core/src/attention/), [attention.feature](features/attention.feature), [tests/attention.rs](crates/tacosgpu-core/tests/attention.rs), [expected words](fixtures/attention/README.md), [oracle](scripts/attention_oracle.py) |
| Configuration of a model: keys and tensors read in its file, the two plans built from them, refusals | [CONFIGURATION.md](docs/CONFIGURATION.md), [model/](crates/tacosgpu-core/src/model/), [configuration.feature](features/configuration.feature), [tests/configuration.rs](crates/tacosgpu-core/tests/configuration.rs), [tests/model_configuration.rs](crates/tacosgpu-core/tests/model_configuration.rs), [records](fixtures/configuration/README.md), [second writing](scripts/model_configuration.py) |
| Weights of a model: each table and each gain of its file as a view that the operators read, checked once at reading, refusals | [WEIGHTS.md](docs/WEIGHTS.md), [model/](crates/tacosgpu-core/src/model/), [weights.feature](features/weights.feature), [tests/weights.rs](crates/tacosgpu-core/tests/weights.rs), [tests/model_weights.rs](crates/tacosgpu-core/tests/model_weights.rs), [record](fixtures/weights/README.md), [second writing](scripts/model_weights.py) |
| One token through one block: the product of a table by a row, the steps of a block, the working row, the scores of the output, the first block of the pinned file against another engine | [BLOCK.md](docs/BLOCK.md), [block/](crates/tacosgpu-core/src/block/), [q1.rs](crates/tacosgpu-core/src/q1.rs), [block.feature](features/block.feature), [tests/block.rs](crates/tacosgpu-core/tests/block.rs), [tests/model_block.rs](crates/tacosgpu-core/tests/model_block.rs), [record of the small model](fixtures/block/README.md), [record of the pinned file](fixtures/bonsai-1.7b/README.md), [second writing](scripts/model_block.py) |
| Tokenizer of a model file: the keys read, the two rows lent, the three ways to read the markers, the cut into pieces and its two tables, the merges, the refusals, the owner's study of the cut | [TOKENIZER.md](docs/TOKENIZER.md), [tokenizer/](crates/tacosgpu-core/src/tokenizer/), [tokenizer.feature](features/tokenizer.feature), [tests/tokenizer.rs](crates/tacosgpu-core/tests/tokenizer.rs), [records](fixtures/tokenizer/README.md) |
| The tokens of a text through every block: the row of a cache for a context, the cache cut in a row of the caller, one call per token, a full cache, the refusals, the scores of the pinned file against another engine | [SESSION.md](docs/SESSION.md), [session/](crates/tacosgpu-core/src/session/), [session.feature](features/session.feature), [tests/session.rs](crates/tacosgpu-core/tests/session.rs), [tests/session_allocation.rs](crates/tacosgpu-core/tests/session_allocation.rs), [tests/model_session.rs](crates/tacosgpu-core/tests/model_session.rs), [record of the small model](fixtures/session/README.md), [record of the pinned file](fixtures/bonsai-1.7b/README.md), [second writing](scripts/model_session.py) |
| Formats of the KV cache: 32 or 16 bits, the rooms that the caller lends, the setting `kv-format` | [KV_CACHE.md](docs/KV_CACHE.md), [kv/](crates/tacosgpu-core/src/kv/), [quantization.feature](features/quantization.feature), [tests/kv_sessions.rs](crates/tacosgpu-core/tests/kv_sessions.rs), [tests/kv_format.rs](crates/tacosgpu-cli/tests/kv_format.rs), [expected words](fixtures/kv/README.md), [oracle](scripts/kv_oracle.py) |
| A text through the model: the chat template recognised by its SHA-256, the layout that it writes, a marker typed by a person read as text, the rows of a conversation, a text joined from its parts, a text out of tokens, the refusals | [TEXT.md](docs/TEXT.md), [conversation/](crates/tacosgpu-core/src/conversation/), [text/](crates/tacosgpu-core/src/text/), [text.feature](features/text.feature), [tests/fingerprint.rs](crates/tacosgpu-core/tests/fingerprint.rs), [tests/conversation.rs](crates/tacosgpu-core/tests/conversation.rs), [tests/text.rs](crates/tacosgpu-core/tests/text.rs), [tests/text_allocation.rs](crates/tacosgpu-core/tests/text_allocation.rs), [tests/model_text.rs](crates/tacosgpu-core/tests/model_text.rs), [records of the small vocabulary](fixtures/text/README.md), [record of the pinned file](fixtures/bonsai-1.7b/README.md#conversations), [reference_chat.cpp](reference/reference_chat.cpp), [reference_chat.py](scripts/reference_chat.py), [text_fingerprints.py](scripts/text_fingerprints.py) |
| Greedy choice, stopping and isolated generation | [Generation](docs/GENERATION.md), [scenarios](features/generation.feature), [code](crates/tacosgpu-core/src/session/greedy/mod.rs) |
| All S12 logits, scalar F32 limits and differences from llama.cpp | [Measurements](docs/LOGITS.md), [S13 and S14](crates/tacosgpu-core/tests/model_logits.rs), [oracle](crates/tacosgpu-core/tests/support/logits/oracle.rs), [golden scores](fixtures/bonsai-1.7b/scalar_logits.tsv) |
| TG-009 buffer admission, session ownership and cancellation | [Plan](docs/MEMORY.md#native-buffer-budget), [arena](crates/tacosgpu-core/src/memory/arena.rs), [budget](crates/tacosgpu-cli/src/budget.rs), [request](crates/tacosgpu-cli/src/request.rs), [allocation tests](crates/tacosgpu-cli/tests/allocation.rs) |
| Offline command, streaming and process errors | [CLI guide](docs/CLI.md), [scenarios](features/cli.feature), [entry point](crates/tacosgpu-cli/src/main.rs), [command tests](crates/tacosgpu-cli/tests/command.rs), [model tests](crates/tacosgpu-cli/tests/pinned.rs) |
| Pinned generation, JSON/CSV, memory limits and A01 | [Protocol](docs/BENCHMARK.md), [driver](scripts/benchmark_generation.py), [worker](crates/tacosgpu-bench/src/bin/generation/main.rs), [replay](crates/tacosgpu-bench/examples/verify_choices.rs), [scenarios](features/benchmark.feature), [tests](crates/tacosgpu-bench/tests/generation.rs) |
| TG-011 bounded WebGPU projection, WGSL and device loss | [Guide](docs/WEBGPU.md), [Rust planner](crates/tacosgpu-gpu/src/lib.rs), [bridge](web/gpu/index.mjs), [kernel](web/gpu/q1.wgsl), [browser test](web/gpu/tests/browser.mjs) |
| Plan of a whole model on a graphics card, its shaders, the code that follows it | [Guide](docs/WEBGPU.md#the-plan-of-a-whole-model), [crate](crates/tacosgpu-gpu/src/lib.rs), [shaders](crates/tacosgpu-gpu/kernels), [expected values](fixtures/hybrid/GPU_PLAN.md), [scenarios](features/gpu.feature), [tests](crates/tacosgpu-gpu/tests) |
| TG-011 greedy generation on the graphics card of a browser | [Guide](docs/WEBGPU_GENERATION.md), [what follows the plan](crates/tacosgpu-gpu/src/run/mod.rs), [what it asks of the card](crates/tacosgpu-web/src/card/host.rs), [which card of the browser](web/gpu/find-card.mjs), [what drives it](web/gpu/card.mjs), [test](web/gpu/tests/generation.mjs) |
| The command on a graphics card, without a browser | [Guide](docs/NATIVE_CARD.md), [driver](crates/tacosgpu-native/src/card/mod.rs), [what the command asks of it](crates/tacosgpu-cli/src/card/mod.rs), [scenarios](features/gpu.feature), [judge](crates/tacosgpu-native/tests/judge.rs), [simulated card](crates/tacosgpu-cli/tests/on_a_card.rs) |
| Native ARM64 defaults, helper lifetimes and fallback | [Selection](docs/NATIVE.md), [request engine](crates/tacosgpu-cli/src/engine/mod.rs), [core interface](crates/tacosgpu-core/src/block/projection.rs), [pinned score check](crates/tacosgpu-cli/src/engine/pinned.rs) |
| Lab comparison of helpers within one Android generation | [Adapter](research/oneplus/reuse/README.md), [driver](research/oneplus/reuse-run/README.md), [matched trials](icm/runs/s3-thread-reuse/03-validation.md) |
| Experimental four-row projections on ARM | [Method](docs/PANELS.md), [kernel](crates/tacosgpu-core/src/q1_panel.rs), [tests](crates/tacosgpu-core/tests/q1_panel.rs), [measurements](icm/runs/s3-arm-panels/03-validation.md) |
| CPU component profile | [Method](docs/BENCHMARK.md#profile-block-zero-at-32-and-512-tokens), [worker](crates/tacosgpu-bench/src/bin/profile/main.rs), [CSV](scripts/profile_summary.py) |
| Microbenchmarks | [tacosgpu-bench](crates/tacosgpu-bench/src/main.rs), [the cut of a text](crates/tacosgpu-bench/src/bin/pieces.rs), [PO](docs/PO.md) |
| Q1_0 and KV experiments, model sensitivity, source pins | [LaTeX](research/edge/paper/), [Markdown](research/edge/RESULTS.fr.md), [reproduction](research/edge/README.md), [papers](research/edge/SOURCES.md) |
| What to take from Magnitude: decode floors, one-bit admission, ranked experiments | [Findings](research/magnitude/RESULTS.fr.md), [reproduction](research/magnitude/README.md), [their code, line by line](research/magnitude/SOURCES.md), [measured rows](research/magnitude/floors.csv) |
| What to take from HorizonKV for the KV cache: pages of 16 positions, exact prefill, session, and a probe on the real weights | [Findings](research/horizonkv/RESULTS.fr.md), [reproduction](research/horizonkv/README.md), [their code, line by line](research/horizonkv/SOURCES.md), [decision rule](research/horizonkv/criteria.md) |
| Tree of conjectures over the R&D record: what the measurements refute, what stands, what to test next, and the [check](scripts/check_conjectures.py) that holds it to the record | [Findings](research/conjectures/RESULTS.fr.md), [computed tree](research/conjectures/ARBRE.fr.md), [reproduction](research/conjectures/README.md), [rules of the trials](research/conjectures/trials/criteria.md) |
| Verification | [CI](.github/workflows/ci.yml), [what each job runs](ci/README.md), [scripts/](scripts/), [development](docs/DEVELOPMENT.md) |
| TG-013 hybrid research | [Import and evaluation](research/hybrid/README.md), [external terms](docs/LICENSING.md#optional-hybrid-lab), [scope](icm/runs/s7-hybrid-mobile/01-scope.md) |
| TG-012 ordered RTX projections | [Guide](research/prefill/RTX.fr.md), [shader](research/prefill/fma.wgsl), [results](icm/runs/s6-rtx-projections/03-validation.md) |
| TG-012 architecture selection | [Policy](research/prefill/architecture.mjs), [guide](research/prefill/ARCHITECTURE.fr.md), [results](icm/runs/s6-architecture-policy/03-validation.md) |
| TG-012 permanent KV comparison | [Protocol](research/prefill/PARTAGE.fr.md), [paired reducer](research/prefill/profile/sharing.mjs), [results](icm/runs/s6-permanent-kv/03-validation.md) |
| TG-012 calibration impact | [Method](research/prefill/IMPACT.fr.md), [resident trial](research/prefill/profile/impact-trial.mjs), [results](icm/runs/s6-calibration-impact/03-validation.md) |
| TG-012 per-device attention calibration | [Guide](research/prefill/CALIBRAGE.fr.md), [rule](research/prefill/calibrate.mjs), [worker](research/prefill/calibration.mjs), [results](icm/runs/s6-device-calibration/03-validation.md) |
| TG-012 adaptive attention | [Guide](research/prefill/ADAPTIVE.fr.md), [selector](research/prefill/adaptive.mjs), [boundary replay](research/prefill/tests/switch.mjs), [session controls](icm/runs/s6-adaptive-attention/03-validation.md) |
| TG-012 attention timing and final score rows | [Profile guide](research/prefill/profile/README.md), [kernel timing](research/prefill/profile/run.mjs), [CPU export](crates/tacosgpu-bench/examples/prompt_scores.rs), [GPU replay](research/prefill/profile/quality.mjs), [results](icm/runs/s6-attention-profile/03-validation.md) |
| TG-012 fused packing and grouped-query KV reuse | [Lab](research/prefill/DECODE.fr.md), [selection](research/prefill/variants.mjs), [measured rows](research/prefill/decode.csv), [evidence](icm/runs/s6-gpu-variants/03-validation.md) |
| TG-012 OnePlus, projection lanes and literature | [Findings and optional build](research/prefill/ADRENO.fr.md), [trials](research/prefill/oneplus.csv), [limits](icm/runs/s6-adreno/03-validation.md) |
| TG-012 experimental WebGPU prefill and striped attention | [Build](research/prefill/README.md), [graph](research/prefill/graph.mjs), [numerical check](research/prefill/tests/attention.mjs), [measured effects](icm/runs/s6-prefill-lab/03-validation.md) |
| TG-012 desktop BitGPU comparison | [Protocol](docs/WEBGPU_GENERATION.md#longer-paired-input), [input cases](web/gpu/tests/workload.mjs), [runner](web/gpu/tests/comparison.mjs), [128-token results](icm/runs/s6-long-input/03-validation.md) |
| TG-012 local browser measurements and JSON/CSV | [Guide](docs/WEB.md#local-performance-report), [clock math](web/standalone/measurements.mjs), [chart and export](web/standalone/report.mjs), [tests](web/tests/measurements.mjs) |
| Home page with a chat, live figures and the pick for the device | [Guide](docs/WEB.md#home-page), [builder](web/site/build.mjs), [page](web/site/page.mjs), [chat](web/site/chat/chat.mjs), [claims](web/site/pictures/claims.mjs), [model menu](web/site/models.mjs), [design tokens](web/site/tokens/theme.css), [scenarios](features/site.feature), [tests](web/tests/site.mjs), [token checks](web/tests/site-tokens.mjs), [Chrome checks](web/tests/site-browser.mjs) |
| Offline desktop HTML | [Usage](docs/WEB.md#open-a-single-html-file), [builder](web/standalone/build.mjs), [page](web/standalone/page.mjs), [browser checks](web/tests/standalone-browser.mjs) |
| Single-worker WASM preparation and local GGUF import | [Browser guide](docs/WEB.md), [Rust backend](crates/tacosgpu-web/src/lib.rs), [typed API](web/index.d.mts), [worker](web/worker.mjs), [browser test](web/tests/browser.mjs) |
| Future model, backend and platform behavior | [roadmap.feature](features/roadmap.feature), [PO](docs/PO.md) |

## High-level boundaries

- `tacosgpu-core`: portable math, memory accounting, GGUF directory and borrowed tensor data,
  the first operators of the reference path, on rows of values, the configuration that
  a model file fixes, read from its directory, the weights of that file as borrowed
  views, checked once at reading, one token through one block with these weights, the
  tokens of a text through every block in a cache that the caller lends, and the
  tokenizer of that file: from a text to its tokens, from a token to its bytes.
- `tacosgpu-cli` owns the local file, input and session buffers, CPU selection
  and bounded native helpers. It calls the core for tokenization, chat
  formatting, generation and UTF-8 decoding.
- `tacosgpu-bench`: kernel and text microbenchmarks plus a generation
  worker that reuses the CLI loader, engine and prepared session. Python owns repeated
  trials, device sensors and result files.
- `tacosgpu-gpu` counts what a model asks of a graphics card, holds the shaders and
  follows that plan on any card that answers a few demands. It knows no browser and
  no driver.
- `tacosgpu-native` is the command with a graphics card, through Vulkan. It stays out of
  the workspace, with its own lock: no other crate takes one from elsewhere.
- `tacosgpu-web` owns the bounded WASM model bytes and one generation at a
  time, from a text or from the messages of a conversation. The page controls
  the dedicated worker lifetime.
- `web/site` is a caller of the public browser API, like any other page. It
  owns the download, the conversation kept between calls and the figures.
- `icm/`: work orchestration and compact evidence; not runtime code.
- The GGUF reader locates tensors in bytes the caller already holds. The configuration
  reads no weight. The weights are views: nothing is copied. A block takes one token at
  a time, in rows that the caller owns. A cache keeps the keys and the values of a text
  in one row that the caller lends, of a length that the context fixes; one call takes
  a token through every block, and a full cache refuses the next token. It takes
  numbers of tokens. The tokenizer takes a text that the caller gives whole. The
  template of the pinned model, and no other, writes a conversation: its markers are
  written by the tokens that the vocabulary gives for them, everything else is read
  with no marker. The parts of a text are joined in a row that the caller lends, and
  the bytes of tokens come out as whole characters. Greedy generation feeds one
  chosen ID back into a session per call. The native engine can schedule Q1 projections across disjoint stripes.

Do not infer model-level support or acceleration from a passing microkernel test.
Use the active work item for exact scope and acceptance criteria.
