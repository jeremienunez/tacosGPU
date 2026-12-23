# Context map — TacosGPU

Read this map before loading the entire repository. Navigate by task.

| Task | Authoritative context |
|---|---|
| Product scope, target hardware, metrics, references and sprint requirements | [docs/PO.md](docs/PO.md) |
| Current work, dependencies and next actions | [TODO.md](TODO.md), [icm/active.md](icm/active.md) |
| Previous agent handoff, decisions and test evidence | [CHANGELOG.md](CHANGELOG.md) |
| Engineering constraints and agent workflow | [AGENTS.md](AGENTS.md), [icm/CONTEXT.md](icm/CONTEXT.md) |
| BDD status and mapping | [docs/BDD.md](docs/BDD.md), [features/](features/), [tests/bdd.rs](crates/tacosgpu-core/tests/bdd.rs) |
| Synthetic binary/ternary formats and kernels | [FORMAT.md](docs/FORMAT.md), [matrix.rs](crates/tacosgpu-core/src/matrix.rs), [quantization.feature](features/quantization.feature) |
| Actual GGML Q1_0 payload | [q1.rs](crates/tacosgpu-core/src/q1.rs), [FORMAT.md](docs/FORMAT.md), [quantization.feature](features/quantization.feature) |
| Memory budgets and overflow | [memory.rs](crates/tacosgpu-core/src/memory.rs), [memory.feature](features/memory.feature) |
| Benchmarks | [tacosgpu-bench](crates/tacosgpu-bench/src/main.rs), [PO](docs/PO.md) |
| Q1_0 and KV experiments, model sensitivity, source pins | [LaTeX](research/edge/paper/), [Markdown](research/edge/RESULTS.fr.md), [reproduction](research/edge/README.md), [papers](research/edge/SOURCES.md) |
| Verification | [CI](.github/workflows/ci.yml), [scripts/](scripts/), [development](docs/DEVELOPMENT.md) |
| Future model, backend and platform behavior | [roadmap.feature](features/roadmap.feature), [PO](docs/PO.md) |

## High-level boundaries

- `tacosgpu-core`: portable math, memory accounting and borrowed tensor data.
- `tacosgpu-bench`: synthetic microbenchmarks, not model generation.
- `icm/`: work orchestration and compact evidence; not runtime code.
- Full GGUF loading, generation and optimized target backends are separate future slices.

Do not infer model-level support or acceleration from a passing microkernel test.
Use the active work item for exact scope and acceptance criteria.
