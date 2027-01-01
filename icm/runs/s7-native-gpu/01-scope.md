# TG-013 · A graphics card without a browser

The code that [follows a plan on a card](../s7-hybrid-engine/01-scope.md#the-kernels-and-the-page)
runs in a browser alone. This run gives it a native program: the same plan and the same kernels,
on Vulkan, through `wgpu`. It goes in small slices.

## The setting, and the build that has no card

On `feature/tg-013-native-gpu` from `426a1c7`. The owner opened the table of the settings to this
run on 2027-01-01.

1. One more setting, `backend`: `cpu` or `gpu`, by `--backend` or by `--set backend=gpu`. The
   [table](../../../crates/tacosgpu-core/src/settings/table.rs) writes no default. The command line
   has one, `cpu`, in its [default configuration](../../../crates/tacosgpu-cli/default.settings).
2. The usual program has no graphics card. Asked for one, it refuses by the name of the setting,
   before any file is opened. The processor never stands in for the card.
3. A [check](../../../scripts/check_dependencies.py) refuses a crate from elsewhere in any manifest
   or lock of the repository, but in `crates/tacosgpu-native`, and refuses that one of ours depends
   on it. So the usual build stays offline, at the minimum Rust version.

Acceptance: [W103](../../../features/gpu.feature). W101, W102 and W104 are written beside it, for
the next slices.

| Refusal | Exit | Reason given |
| :--- | :--- | :--- |
| `gpu` asked of the usual program, for a generation or a plan, on a file of either kind | 2 | `--backend: this program computes on the processor alone (cpu); it is built without a graphics card` |
| another word | 2 | `--backend: expected cpu\|gpu` |
| a manifest or a lock that takes a crate from elsewhere | check | the file, the crate, and the only place that may |

Every other command gives what it gave. `--trace-settings` has one more line.

Outside: the program itself, which comes next. No speed is claimed: no leaf of the tree of
conjectures is tested.
