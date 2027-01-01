# TG-013 · The model file gives the context and the generation

On `feature/tg-013-default-config` from `6ac0dc3`. The owner decided on 2026-12-31 that no
default is written in the engine, and on 2027-01-01 that the context, the generation and the
KV cache are those of the GGUF file.

Today `--context` and `--max-new-tokens` are required, the table of the settings holds two
defaults (`activation`, `activation-group`), and the memory of the whole context is written
when a request opens.

What changes:

1. Without `--context`, the context is the length that the file declares. Without
   `--max-new-tokens`, the generation goes to the end of the text or of that context. The rule
   stands in the [table of the settings](../../../crates/tacosgpu-core/src/settings/table.rs).
2. What a model file does not say comes from one file, `crates/tacosgpu-cli/default.settings`:
   the two settings of the activation. It holds no context and no quota.
3. The order: an option or `--set`, then that file, then the model file. `--trace-settings`
   says which one answered for each setting.
4. The core holds no default. A switch that nobody gives is off.
5. The memory of a context is asked for at once, and the system gives its pages as the text
   writes them. A context whose room is refused names `--context`. No smaller context is taken.
6. The [check of numbers](../../../scripts/check_literals.py) refuses a default written anywhere
   else. What a later slice removes is listed there, with that slice.

Acceptance: [N09, N10, N11 and N13](../../../features/settings.feature),
[M16](../../../features/memory.feature). N01, L01, L18 and M12 change their text with the rule.
39 recorded commands of the 1.7B file and 195 more on both paths give the same bytes when they
give their settings.

| Refusal | Exit | Reason given |
| :--- | :--- | :--- |
| `--model` is not given | 2 | `missing --model` |
| a context of zero, or longer than the file declares | 2 | `expected --context 1..=` that length |
| neither setting given, and the file cannot be opened | 1 | `cannot open model` |
| a context, given or not, whose plan the budget does not hold | 1 | `InsufficientMemory`, with the bytes that it takes |
| a context, given or not, whose room the machine refuses | 1 | names `--context` |

Once a room is granted, the system may still stop the program while the text fills it: a limit,
which the memory page says.

Outside: the web module, which still asks its caller for both settings (next slice); the graphics
card; the README. A budget judged before the file is opened is [already done](../s7-budget-before-opening/03-validation.md).

No speed and no share of memory is claimed: no leaf of the tree of conjectures is tested.
