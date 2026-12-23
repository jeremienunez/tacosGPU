# Active work item

run_id: s1-gguf-parser

- Task: TG-001 / S1 — bounded GGUF v3 reader.
- Scope: [01-scope.md](runs/s1-gguf-parser/01-scope.md).
- Scope gate: [01-scope.check.md](runs/s1-gguf-parser/01-scope.check.md).
- Implementation: [02-implementation.md](runs/s1-gguf-parser/02-implementation.md).
- Validation: [03-validation.md](runs/s1-gguf-parser/03-validation.md) and its
  [gate](runs/s1-gguf-parser/03-validation.check.md), which waits for a native ARM64 run.

Derive stage status from the run's actual gate files, not from this pointer.
Next unpassed stage: run `python3 scripts/check_icm.py` from repository root.
