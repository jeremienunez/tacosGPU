# TG-009 ready for review

Branch `feature/tg-009-memory` starts at the
[#41 merge](https://github.com/jeremienunez/tacosGPU/pull/41) on main.
The [scope](01-scope.md), [implementation](02-implementation.md) and
[results](03-validation.md) cover US-07 for one native request.
Use the [CLI guide](../../../docs/CLI.md#check-a-budget) and
[budget ledger](../../../docs/MEMORY.md#native-buffer-budget).

- The caller may set a byte budget. Existing invocations keep their
  dispatch policy. No runtime dependency or forced RAM ceiling was added.
- The [BDD matrix](../../../docs/BDD.md) includes M09–M12. Only the
  existing TG-009 marker changes state in [TODO](../../../TODO.md).
  The README and roadmap publishing workflow are unchanged.
- The parallel TG-010 worktree is independent. The cross-branch smoke
  test used a temporary export.
- Published the verified TG-009 branch at `1c1f41a` to origin for
  [review against main](https://github.com/jeremienunez/tacosGPU/compare/main...feature/tg-009-memory).
  This publication note changes no executable code. Remote check outcomes
  belong to the pull request.

Next, reuse the checked layout in TG-010 and account for WASM linear
memory and JavaScript staging before mobile browser acceptance. The F32
KV size, cancellation latency and physical low-memory targets remain
separate concerns.
