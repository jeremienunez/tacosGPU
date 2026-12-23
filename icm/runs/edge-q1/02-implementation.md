# Experiment implementation

- [Research scripts and instructions](../../../research/edge/README.md) live outside Cargo.
  The lab invokes the actual Q1Matrix, a sign-flip kernel and table variants.
  [Projection jobs](../../../.github/workflows/edge-lab.yml) cover ARM64, x86-64 and Chrome.
- [Model jobs](../../../.github/workflows/edge-probe.yml) check a disposable, pinned
  checkpoint. The Python probe establishes relative precision sensitivity.
  Rust replays individual layer inputs. No generated model or token data is tracked.
- [Mathematical checks](../../../research/edge/test_lab.py) isolate activation overflow,
  rounding, causal grouping, log partition accumulation, cache budgets and layouts.
  Reproduction commands and required data are in the research README.
- No production code, runtime dependencies, scenario status or source layouts changed.
  The fixed offsets apply to one digest only. The product parser still needs TG-001.
