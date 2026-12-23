# Active work item

run_id: s1-gguf-parser

- Task: TG-001 / S1 — bounded GGUF v3 reader.
- Scope: [01-scope.md](runs/s1-gguf-parser/01-scope.md).
- Scope gate: [01-scope.check.md](runs/s1-gguf-parser/01-scope.check.md).
- Implementation: [02-implementation.md](runs/s1-gguf-parser/02-implementation.md).
- Validation: [03-validation.md](runs/s1-gguf-parser/03-validation.md) and its
  [gate](runs/s1-gguf-parser/03-validation.check.md).
- Delivery: [04-delivery.md](runs/s1-gguf-parser/04-delivery.md). The work is in an
  open [pull request](https://github.com/jeremienunez/tacosGPU/pull/1). The next item, TG-002, has no run yet:
  create it and move this pointer when that work starts.
- Review: the owner asked for changes on the pull request. The fixes are in the
  [implementation record](runs/s1-gguf-parser/02-implementation.md) and gates 03
  and 04 were renewed on the CI run of `438b286`. The branch convention he then
  asked for is in [correction pull request 2](https://github.com/jeremienunez/tacosGPU/pull/2), to merge into the feature first.
  The split of the reader that its file layout rule requires is on `correction/tg-001-gguf-reader/pr-1-02`.

Derive stage status from the run's actual gate files, not from this pointer.
Next unpassed stage: run `python3 scripts/check_icm.py` from repository root.
