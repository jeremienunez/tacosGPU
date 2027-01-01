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

## The program

On `feature/tg-013-native-card`, from the slice above.

1. `crates/tacosgpu-native`, outside the workspace: a driver of a card through `wgpu` 31.0.1, Vulkan
   and WGSL alone, and the program `tacosgpu`. It follows the plan and the shaders that a page
   follows. It decides nothing, and sets no threshold of memory.
2. The command of `tacosgpu-cli` takes the card that a program finds (`command_on`). Every option
   keeps its meaning on a card. A card that is missing, lost or too small refuses by the name of the
   option, and the processor computes nothing in its place. A card that is full on the way ends the
   text, with its tokens.
3. The proofs that a page runs on a card run on this one too, then on the card that Vulkan makes in
   software. A kind of card that the machine has not is said to be ignored.
4. A hosted job of its own compiles the crate and runs nothing of it. The records of the plan and of
   its memory, and the tests of the web module on 32 bits, enter the hosted checks.

Acceptance: W101, W102 and W104 of [gpu.feature](../../../features/gpu.feature), then L19 of
[cli.feature](../../../features/cli.feature) on the published 1.7B file.

`steps` and `lanes` of the plan stay in [a file](../../../crates/tacosgpu-cli/card.settings) of the
command line. To make options of them is to open the table of the settings, which the web module
reads too: it comes with the formats of the keys and values.

Outside: the bench, which comes next; a phone; any claim of speed.
