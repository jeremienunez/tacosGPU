# TacosGPU repository engineering instructions

- Start from docs/PO.md, docs/BDD.md and the matching features/*.feature scenario.
- Rust-first, edge-first; preserve no_std dependency-free core unless a measured ADR justifies a change.
- Implement correctness before optimizing. Add a reference implementation or fixture, with deterministic outputs and failure cases.
- Keep @implemented scenario IDs mapped one-to-one to Rust tests; no dummy assertions. Mark future tests @planned.
- Before a change is declared verified, run check_bdd.py, check_oracle.py and cargo test. If the toolchain is missing, report that rather than claiming success.
- For performance, compare on identical device, model, input, dtype, context and quality. Separate microkernel throughput from full-model tok/s. Record memory and energy only where measured.
- Avoid unsafe unless necessary, with safety invariant and test; avoid hidden allocations, unbounded sizes, and runtime dependencies in core.
- No model files or credentials in Git. Verify third-party licenses and do not claim GGUF compatibility from internal synthetic layouts.
- Keep PRs focused and update status and documentation with test evidence.
- Follow the branch names and the correction cycle in [CONTRIBUTING.md](../../CONTRIBUTING.md): no commit on main, no correction pushed to a feature under review.
